//! O time depois de formado: nome e capitão (o organizador, e o capitão no
//! nome, até o torneio encerrar) e a substituição de um jogador pelo
//! organizador com o torneio em andamento. Quem joga cada mapa é quem está
//! no time e na comunidade quando o mapa é enviado (o banco grava), então a
//! substituição vale a partir do próximo mapa enviado; no veto, o elenco da
//! escolha simultânea muda na hora.

use axum::{Json, extract::State};
use sqlx::PgConnection;

use super::{
    db,
    formation::formation,
    lineup::lineup_changed,
    team::{audit_target, captain_passed},
    types::{Substitution, TeamFormation, TeamPath, UpdateTeam},
};
use crate::{
    AppState,
    audit::{self, Action, Changes},
    outbox::{self, Event, Notice, NoticeKind},
    shared::{ApiError, ErrorBody, JsonBody, PathParams, text::clean_text},
    tenants::{Organizer, Role, TenantMember},
    tournaments::{self, StoredTournament, TournamentStatus},
};

/// Tamanho do nome do time (o mesmo check está na tabela).
const MAX_NAME: usize = 40;

const NOT_FOUND: ApiError = ApiError::not_found("tournament.not_found");
const TEAM_NOT_FOUND: ApiError = ApiError::not_found("team.not_found");

#[utoipa::path(
    patch,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time"),
    ),
    request_body = UpdateTeam,
    responses(
        (status = OK, body = TeamFormation, description = "Nome e capitão gravados (o mesmo valor não muda nada)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "team.not_captain (o nome é do organizador e do capitão), tenant.forbidden (o capitão é só do organizador)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.finished, team.name_taken, team.withdrawn (o capitão do time desistido não muda)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "team.name_invalid {max}, team.captain_invalid (não é jogador do time), request.invalid_body"),
    )
)]
pub async fn update_team(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TeamPath>,
    JsonBody(body): JsonBody<UpdateTeam>,
) -> Result<Json<TeamFormation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let tournament =
        tournaments::find_visible_for_update(&mut tx, &member, &path.tournament).await?;
    if !tournament.setup.teams() {
        return Err(ApiError::conflict("tournament.not_tdm"));
    }
    let team = db::lock_team(&mut tx, tournament.id, path.team)
        .await?
        .ok_or(TEAM_NOT_FOUND)?;
    let organizer = member.role >= Role::Organizer;
    // O desistido guarda o capitão de quando desistiu, que pode estar em
    // outro time: o nome é de quem é capitão e está no time.
    let captain_here = team.captain == member.user.id && team.members.contains(&member.user.id);
    if !organizer && !captain_here {
        return Err(ApiError::forbidden("team.not_captain"));
    }
    if body.captain.is_some() && !organizer {
        return Err(ApiError::forbidden("tenant.forbidden"));
    }
    if tournament.status.is_finished() {
        return Err(ApiError::conflict("tournament.finished"));
    }
    let mut name = team.name.clone();
    if let Some(raw) = &body.name {
        name = match raw.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(raw) => Some(
                clean_text(raw, MAX_NAME, "team.name_invalid")
                    .map_err(|e| e.with_params([("max", MAX_NAME as i64)]))?,
            ),
        };
        db::set_name(&mut tx, tournament.id, team.id, name.as_deref()).await?;
    }
    let mut captain = team.captain;
    if let Some(new) = body.captain
        && new != team.captain
    {
        // O capitão do desistido dá o nome do time sem nome, que não muda.
        if team.withdrawn {
            return Err(ApiError::conflict("team.withdrawn"));
        }
        if !team.members.contains(&new) {
            return Err(ApiError::invalid("team.captain_invalid"));
        }
        db::set_captain(&mut tx, tournament.id, team.id, new).await?;
        captain = new;
    }
    let diff = Changes::new()
        .set("name", &team.name, &name)
        .set("captain", team.captain, captain);
    if !diff.is_empty() {
        let target = audit_target(true, team.id, name.as_deref(), captain);
        let entry = tournament.audit_by(Action::TeamRosterChanged, member.user.id);
        audit::record(&mut tx, entry.target(target).changes(diff)).await?;
    }
    tournaments::changed(&mut tx, tournament.id).await?;
    let formation = formation(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(Json(formation))
}

/// O torneio TDM em andamento, travado, e o time `path.team`, travado: o que
/// a substituição e a saída de um jogador conferem. 409
/// `tournament.not_tdm`, `tournament.not_in_progress`, `team.not_in_bracket`
/// (ficou fora da chave) e `team.withdrawn` (desistiu).
pub(super) async fn in_play<R>(
    conn: &mut PgConnection,
    member: &TenantMember<R>,
    path: &TeamPath,
) -> Result<(StoredTournament, db::TeamRow), ApiError> {
    let tournament = tournaments::find_for_update(conn, member.tenant, &path.tournament, None)
        .await?
        .ok_or(NOT_FOUND)?;
    let team = playing_team(conn, &tournament, path.team).await?;
    Ok((tournament, team))
}

/// O time `team` de `tournament` (já travado), travado, se o torneio é um
/// TDM em andamento e o time está na chave sem ter desistido: os 409 de
/// `in_play`, e 404 `team.not_found`.
pub(super) async fn playing_team(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    team: i64,
) -> Result<db::TeamRow, ApiError> {
    if !tournament.setup.teams() {
        return Err(ApiError::conflict("tournament.not_tdm"));
    }
    if tournament.status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    lock_in_play(conn, tournament, team).await
}

/// O time `team` de `tournament` (já travado e em andamento), travado, se
/// ainda joga: 409 `team.not_in_bracket` (ficou fora da chave) e
/// `team.withdrawn` (desistiu).
pub(super) async fn lock_in_play(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    team: i64,
) -> Result<db::TeamRow, ApiError> {
    let team = db::lock_team(conn, tournament.id, team)
        .await?
        .ok_or(TEAM_NOT_FOUND)?;
    if team.seed.is_none() {
        return Err(ApiError::conflict("team.not_in_bracket"));
    }
    if team.withdrawn {
        return Err(ApiError::conflict("team.withdrawn"));
    }
    Ok(team)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}/substitution",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time"),
    ),
    request_body = Substitution,
    responses(
        (status = OK, body = TeamFormation, description = "Com o torneio em andamento, `out` sai do time (fica inscrito, sem time) e `in` entra: um reserva, um jogador de outro time da chave (que fica desfalcado, sem W.O.; o desistido pode ficar sem ninguém) ou outro membro ativo da comunidade, que fica inscrito já no time. Quem vem de outro time recebe o aviso `team.moved`, e se era o capitão de lá, a capitania de lá passa adiante. Vale a partir do próximo mapa enviado (a escalação de cada mapa é gravada no envio) e, no veto em andamento, na escolha simultânea de campeões. Se `out` era o capitão, a capitania passa ao jogador do time inscrito há mais tempo"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found, member.not_found (quem entra não é membro ativo)"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, team.not_in_bracket, team.withdrawn (desistiu), team.player_in_team (quem entra já é deste time, ou de um time fora da chave), team.last_active_player (quem entra é o último jogador na comunidade de um time que não desistiu: o caso é juntar os times), team.player_dropped (quem entra saiu do torneio)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "team.member_invalid (quem sai não é do time, ou é o mesmo que entra), request.invalid_body"),
    )
)]
pub async fn substitute(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TeamPath>,
    JsonBody(body): JsonBody<Substitution>,
) -> Result<Json<TeamFormation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let (tournament, team) = in_play(&mut tx, &member, &path).await?;
    if !team.members.contains(&body.out) || body.out == body.sub {
        return Err(ApiError::invalid("team.member_invalid"));
    }
    let players = db::players(&mut tx, tournament.id).await?;
    let mut from = None;
    let mut origin_captain = None;
    match players.iter().find(|p| p.user_id == body.sub) {
        Some(p) if p.team_id == Some(team.id) => {
            return Err(ApiError::conflict("team.player_in_team"));
        }
        Some(p) if p.dropped => return Err(ApiError::conflict("team.player_dropped")),
        Some(p) if p.left => return Err(ApiError::not_found("member.not_found")),
        Some(p) => {
            if let Some(origin) = p.team_id {
                origin_captain =
                    leave_origin(&mut tx, &tournament, &players, origin, body.sub).await?;
                from = Some(origin);
            }
            db::set_team(&mut tx, tournament.id, body.sub, Some(team.id)).await?;
        }
        None => {
            let inserted = db::insert_substitute(
                &mut tx,
                member.tenant,
                tournament.id,
                body.sub,
                team.id,
                member.user.id,
            )
            .await?;
            if !inserted {
                return Err(ApiError::not_found("member.not_found"));
            }
        }
    }
    let captain = db::hand_over(&mut tx, tournament.id, team.id, body.out, true).await?;
    db::set_team(&mut tx, tournament.id, body.out, None).await?;
    let target = audit_target(true, team.id, team.name.as_deref(), team.captain);
    let mut entry = tournament
        .audit_by(Action::TeamSubstituted, member.user.id)
        .target(target)
        .detail("out", body.out)
        .detail("in", body.sub);
    if let Some(next) = captain {
        entry = entry.detail("captain", captain_passed(body.out, next));
    }
    if let Some(origin) = from {
        entry = entry.detail("from", origin);
        notify_moved(&mut tx, &tournament, team.id, &[body.sub]).await?;
    }
    if let Some(next) = origin_captain {
        entry = entry.detail("from_captain", captain_passed(body.sub, next));
    }
    audit::record(&mut tx, entry).await?;
    tournaments::changed(&mut tx, tournament.id).await?;
    lineup_changed(&mut tx, &tournament).await?;
    let formation = formation(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(Json(formation))
}

/// `user` sai do time `origin` do torneio em andamento para entrar em outro:
/// só de um time da chave (fora dela, 409 `team.player_in_team`), e nunca o
/// último jogador na comunidade de um time que não desistiu (409
/// `team.last_active_player`: o caso é juntar os times). O desistido pode
/// ficar sem ninguém e guarda o capitão de quando desistiu (o nome do time
/// sem nome não muda); no outro, se ele era o capitão, a capitania passa
/// adiante (`pass_captaincy`), e devolve o novo capitão de lá.
async fn leave_origin(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    players: &[db::Player],
    origin: i64,
    user: i64,
) -> Result<Option<i64>, ApiError> {
    let team = db::lock_team(conn, tournament.id, origin)
        .await?
        .ok_or_else(ApiError::internal)?;
    if team.seed.is_none() {
        return Err(ApiError::conflict("team.player_in_team"));
    }
    let others_active = players
        .iter()
        .any(|p| p.team_id == Some(origin) && p.user_id != user && !p.left);
    if !team.withdrawn && !others_active {
        return Err(ApiError::conflict("team.last_active_player"));
    }
    if !team.withdrawn && team.captain == user {
        return Ok(pass_captaincy(conn, tournament, origin, user).await?);
    }
    Ok(None)
}

/// A capitania de `team` passa de `leaving` (o capitão) ao jogador inscrito
/// há mais tempo que fica, de preferência um que continua na comunidade; sem
/// ninguém, o capitão fica. O desistido guarda o capitão de quando desistiu
/// (`hand_over`). Devolve o novo capitão.
pub(super) async fn pass_captaincy(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    team: i64,
    leaving: i64,
) -> Result<Option<i64>, sqlx::Error> {
    match db::hand_over(conn, tournament.id, team, leaving, true).await? {
        Some(next) => Ok(Some(next)),
        None => db::hand_over(conn, tournament.id, team, leaving, false).await,
    }
}

/// O aviso para quem a organização levou de outro time para `team` (com o
/// nome de agora: sem nome, o apelido do capitão), levando à seção Times.
pub(super) async fn notify_moved(
    conn: &mut PgConnection,
    t: &StoredTournament,
    team: i64,
    users: &[i64],
) -> Result<(), ApiError> {
    let name = db::by_ids(conn, t.tenant, &[team])
        .await?
        .pop()
        .map(|team| team.display_name())
        .unwrap_or_default();
    let address = t.address();
    let notice = Notice {
        kind: NoticeKind::TeamMoved {
            tournament: address.name.clone(),
            team: name,
        },
        path: format!("{}/teams", address.path()),
    };
    outbox::emit(conn, Event::notice(users.iter().copied(), notice)).await?;
    Ok(())
}
