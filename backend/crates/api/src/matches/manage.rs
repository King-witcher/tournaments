//! O que o organizador (organizer ou owner, inclusive em partida que ele
//! joga) faz numa partida: lança um mapa, já confirmado (o próximo, a
//! resolução de um contestado com outro resultado, ou a correção de um
//! confirmado, que pode dizer também o campeão que de fato jogou cada lugar
//! do draft, `played`), e dá W.O. na série. A correção que muda a série decidida
//! refaz a chave por replay e é recusada se contradiz uma partida decidida
//! depois (`correction`). Tudo fica no histórico, com autor e horário.

use axum::{Json, extract::State};
use engine::{
    core::{ChampionId, MatchId, MatchState, ParticipantId, PlayerId},
    series,
};

use super::{
    actions, audit_trail, correction, db, detail, due,
    games::{GameStatus, StoredGame, series_games},
    history::NewEvent,
    outcome, played, settle,
    stage::Stage,
    types::{
        ChampionPlayed, EventKind, GamePath, MatchDetail, MatchPath, ResultInput, SetGame,
        SetResult,
    },
    veto,
};
use crate::{
    AppState,
    audit::{self, Action, Changes},
    shared::{ApiError, ErrorBody, JsonBody, PathParams},
    tenants::{Organizer, TenantMember},
};

#[utoipa::path(
    put,
    path = "/tenants/{slug}/tournaments/{tournament}/matches/{match}/games/{game}",
    tag = "matches",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("match" = String, Path, description = "Partida: wb-1-3, lb-2-1, gf-1-1, rr-2-1, sw-3-2, pl-1-2; da fase 2 em diante, com o prefixo da fase (s2-pl-1-1)"),
        ("game" = i16, Path, description = "Número do mapa na série, a partir de 1"),
    ),
    request_body = SetGame,
    responses(
        (status = OK, body = MatchDetail, description = "Mapa definido pelo organizador, já confirmado: o próximo da série, ou no lugar de um enviado (resolve o contestado, corrige o confirmado, também com o torneio encerrado; a correção mantém a hora da confirmação). Com `champions`, no mapa que já existe, o campeão que de fato jogou cada lugar do draft, sem conferir ban nem repetição; o confirmado que só muda nos campeões fica como estava. Os mapas que ficam depois da decisão da série são anulados. Se a série decidida muda, a chave é refeita; se fica sem decisão, reabre"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, bracket.not_found, match.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "match.not_ready, match.series_decided, match.no_games_left {best_of}, match.game_out_of_order {next}, match.correction_conflicts (uma partida decidida depois deixaria de fechar), match.lineup_unknown (o time desistido sem jogadores nunca jogou um mapa: sem escalação)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "Os do envio (match.map_required, match.map_unknown, match.map_repeated, match.frags_invalid {min, max}, match.game_tied {game}: frags iguais), match.champion_slot_unknown (lugar que o draft do mapa não tem, repetido, ou o mapa ainda não existe), match.champion_unknown, match.comment_invalid, request.invalid_body"),
    )
)]
pub async fn put_game(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<GamePath>,
    JsonBody(body): JsonBody<SetGame>,
) -> Result<Json<MatchDetail>, ApiError> {
    let comment = body.comment.as_deref().map(actions::comment).transpose()?;
    let mut tx = state.db.begin().await?;
    let (tournament, stage) =
        due::lock_stage(&mut tx, &member, &path.tournament, Some(path.key.stage)).await?;
    let m = detail::find(&stage, &path.key)?;
    let sides = playable(m.state)?;
    let games = stage.games_of(m.id);
    let index = actions::game_index(path.game, games.len())?;
    let maps = actions::map_ids(&mut tx, &body.game).await?;
    let new = outcome::game(path.game, sides, &body.game, &maps)?;
    let before = games.get(index).copied();
    let (writes, swaps) = champion_plan(&stage, m.id, before, path.game, body.champions)?;
    let candidate = new.series_game(series::GameStatus::Confirmed);
    let after = series::put(m.best_of, &series_games(&games), index, candidate)?;
    let kind = match games.get(index).map(|g| g.status) {
        Some(GameStatus::Contested) => EventKind::Resolved,
        Some(GameStatus::Confirmed) => EventKind::Corrected,
        Some(GameStatus::Pending) | None => EventKind::Entered,
    };
    let change = correction::series_change(stage.result(m.id), after.decided, sides);
    if let Some(change) = &change {
        correction::void_stale(&mut tx, &member, &tournament, &stage, m.id, change).await?;
    }

    let at = actions::at(&member, &tournament, &stage, &path.key);
    // Mapa confirmado que só ganha campeões: o resultado fica como está.
    let same = before.is_some_and(|g| {
        g.status == GameStatus::Confirmed
            && g.map.as_ref().map(|m| m.id) == Some(new.map)
            && g.frags == Some(new.frags)
    });
    if !same {
        db::put_game(&mut tx, &at, &new, member.user.id).await?;
    }
    if let Some(g) = before {
        db::set_champions(&mut tx, &at, g.id, &writes, member.user.id).await?;
    }
    let event = NewEvent::game(kind, Some(member.user.id), path.game, Some(new.winner_id()))
        .with_comment(comment.as_deref());
    db::insert_event(&mut tx, &at, &event).await?;
    let action = match kind {
        EventKind::Entered => Action::MatchGameEntered,
        _ => Action::MatchGameCorrected,
    };
    let (key, comment) = (&path.key, comment.as_deref());
    let mv = stage.veto_of(m.id);
    let changes = audit_trail::champion_changes(
        audit_trail::game_changes(before, &body.game),
        &swaps,
        |id| champion_name(&stage, id),
        |p| veto::nickname(&stage, mv, PlayerId(p)),
    );
    let entry = audit_trail::game_entry(&member, &tournament, action, key, path.game, comment)
        .changes(changes);
    let entry = match kind {
        EventKind::Resolved => entry.detail("contested", true),
        _ => entry,
    };
    audit::record(&mut tx, entry).await?;
    let beyond: Vec<&StoredGame> = games
        .iter()
        .enumerate()
        .filter(|(i, _)| *i >= after.standing && *i != index)
        .map(|(_, g)| *g)
        .collect();
    settle::void(&mut tx, &at, &beyond, Some(member.user.id)).await?;
    if let Some(change) = change {
        let series = (&path.key, m.best_of);
        correction::write(&mut tx, &member, &tournament, &stage, series, sides, change).await?;
    }
    let detail = actions::respond(&mut tx, &member, tournament, &stage, &path.key).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

#[utoipa::path(
    put,
    path = "/tenants/{slug}/tournaments/{tournament}/matches/{match}/result",
    tag = "matches",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("match" = String, Path, description = "Partida: wb-1-3, lb-2-1, gf-1-1, rr-2-1, sw-3-2, pl-1-2; da fase 2 em diante, com o prefixo da fase (s2-pl-1-1)"),
    ),
    request_body = SetResult,
    responses(
        (status = OK, body = MatchDetail, description = "W.O. na série inteira, dado pelo organizador: numa partida pronta ou no lugar da série decidida (também com o torneio encerrado). Os mapas confirmados ficam até o primeiro sem confirmar; dele em diante, são anulados. A correção refaz a chave; mapas de partidas cujos lados mudaram são anulados; o torneio encerra ou volta para em andamento conforme a chave"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, bracket.not_found, match.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "match.not_ready, match.correction_conflicts (uma partida decidida depois deixaria de fechar)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "match.comment_invalid, request.invalid_body"),
    )
)]
pub async fn set_result(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<MatchPath>,
    JsonBody(body): JsonBody<SetResult>,
) -> Result<Json<MatchDetail>, ApiError> {
    let comment = body.comment.as_deref().map(actions::comment).transpose()?;
    let mut tx = state.db.begin().await?;
    let (tournament, stage) =
        due::lock_stage(&mut tx, &member, &path.tournament, Some(path.key.stage)).await?;
    let m = detail::find(&stage, &path.key)?;
    let sides = playable(m.state)?;
    let ResultInput::Walkover { winner } = body.result;
    let side = winner;
    let outcome = outcome::walkover(sides, winner);
    let winner = winner.of(sides);
    if stage.result(m.id).is_some() {
        let change = correction::Change::Put {
            winner: Some(winner),
            score: None,
        };
        correction::void_stale(&mut tx, &member, &tournament, &stage, m.id, &change).await?;
    }

    let at = actions::at(&member, &tournament, &stage, &path.key);
    let open = settle::unsettled(&stage.games_of(m.id));
    settle::void(&mut tx, &at, &open, Some(member.user.id)).await?;
    db::put_by_organizer(&mut tx, &at, m.best_of, sides, winner, member.user.id).await?;
    let event = NewEvent::series(EventKind::Walkover, Some(member.user.id), Some(outcome))
        .with_comment(comment.as_deref());
    db::insert_event(&mut tx, &at, &event).await?;
    let (key, comment) = (&path.key, comment.as_deref());
    let previous = stage.result(m.id).map(audit_trail::series_result);
    let entry = audit_trail::entry(&member, &tournament, Action::MatchResultSet, key, comment)
        .detail("kind", "walkover")
        .changes(Changes::new().set("result", previous, audit_trail::walkover(side)));
    audit::record(&mut tx, entry).await?;
    let detail = actions::respond(&mut tx, &member, tournament, &stage, &path.key).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

/// O que gravar e o que mudou nos campeões do mapa `game` (`played`):
/// só no mapa que já existe (sem ele, 422 `match.champion_slot_unknown`).
fn champion_plan(
    stage: &Stage,
    id: MatchId,
    before: Option<&StoredGame>,
    game: i16,
    input: Option<Vec<ChampionPlayed>>,
) -> Result<(Vec<played::Write>, Vec<played::Change>), ApiError> {
    let input = input.unwrap_or_default();
    if input.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let before = before.ok_or(ApiError::invalid("match.champion_slot_unknown"))?;
    let slots = played::slots(stage.veto_of(id), game);
    played::plan(&slots, &before.champions, &input, &stage.champions)
}

fn champion_name(stage: &Stage, id: ChampionId) -> String {
    stage
        .champions
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.name.clone())
        .unwrap_or_default()
}

/// Os lados da partida pronta ou decidida (o organizador também corrige).
/// 409 `match.not_ready` antes de os lados existirem.
fn playable(state: MatchState) -> Result<(ParticipantId, ParticipantId), ApiError> {
    match state {
        MatchState::Ready { a, b } | MatchState::Completed { a, b, .. } => Ok((a, b)),
        _ => Err(ApiError::conflict("match.not_ready")),
    }
}
