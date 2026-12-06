//! Tirar um jogador do time com o torneio em andamento, sem pôr ninguém no
//! lugar: o time joga desfalcado (sem W.O.) a partir do próximo mapa
//! enviado. A organização tira (`remove_player`) e escolhe se quem sai fica
//! de reserva (entra de novo numa substituição) ou sai do torneio
//! (`participants.dropped_at`: inscrito como histórico, fora dos reservas e
//! de todo time); o próprio jogador sai (`leave`, pela rota de `lifecycle`,
//! que confere antes se ele ainda tem o que jogar) sempre para fora do
//! torneio. O último jogador do time na comunidade não sai assim: para isso
//! há a desistência.

use axum::{Json, extract::State};
use sqlx::PgConnection;

use super::{
    db,
    formation::formation,
    lineup::lineup_changed,
    roster::{in_play, lock_in_play},
    team::{audit_target, captain_passed},
    types::{PlayerRemoval, RemovalDestination, TeamFormation, TeamPath},
};
use crate::{
    AppState,
    audit::{self, Action, Target},
    outbox::{self, Event, Notice, NoticeKind},
    shared::{ApiError, ErrorBody, JsonBody, PathParams},
    tenants::{Organizer, TenantMember},
    tournaments::{self, StoredTournament},
};

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}/removal",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time"),
    ),
    request_body = PlayerRemoval,
    responses(
        (status = OK, body = TeamFormation, description = "Com o torneio em andamento, `player` sai do time sem substituto e o time joga desfalcado, sem W.O., a partir do próximo mapa enviado. `reserve`: fica inscrito, sem time (reserva). `dropped`: sai do torneio (fica inscrito como histórico, fora dos reservas e de toda substituição; ao desfazer o início, perde a inscrição). Se era o capitão, a capitania passa ao jogador do time na comunidade inscrito há mais tempo. Quem sai recebe o aviso `team.moved_to_reserve` ou `team.dropped` (se continua na comunidade)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, team.not_in_bracket, team.withdrawn (desistiu), team.last_active_player (é o último jogador do time na comunidade: o caso é a desistência)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "team.member_invalid (não é jogador do time), request.invalid_body"),
    )
)]
pub async fn remove_player(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TeamPath>,
    JsonBody(body): JsonBody<PlayerRemoval>,
) -> Result<Json<TeamFormation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let (tournament, team) = in_play(&mut tx, &member, &path).await?;
    let by = member.user.id;
    let out = take_out(
        &mut tx,
        &tournament,
        &team,
        body.player,
        body.destination,
        by,
    )
    .await?;
    let mut entry = tournament
        .audit_by(Action::TeamPlayerRemoved, by)
        .target(out.target)
        .detail("player", body.player)
        .detail("destination", body.destination);
    if let Some(captain) = out.captain {
        entry = entry.detail("captain", captain);
    }
    audit::record(&mut tx, entry).await?;
    if out.active {
        notify(
            &mut tx,
            &tournament,
            out.team,
            body.player,
            body.destination,
        )
        .await?;
    }
    tournaments::changed(&mut tx, tournament.id).await?;
    let formation = formation(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(Json(formation))
}

/// Quem saiu do time (`take_out`), para o registro e os avisos.
pub struct Departure {
    /// O nome do time de antes: sem nome, o apelido do capitão que ele
    /// conhecia, como o `opponent` dos avisos.
    pub team: String,
    /// O time como alvo do registro de auditoria.
    pub target: Target,
    /// O apelido de quem saiu.
    pub nickname: String,
    /// Quem saiu ainda está na comunidade.
    pub active: bool,
    /// Os outros jogadores do time na comunidade, que seguem nele.
    pub teammates: Vec<i64>,
    /// Ele era o capitão, e a capitania passou: `details.captain` do registro.
    pub captain: Option<serde_json::Value>,
}

/// O próprio `user` sai do time `team` de `t` (TDM em andamento, travado) e
/// do torneio (`dropped`, por ele mesmo), sem substituto. 409
/// `team.not_in_bracket`, `team.withdrawn` e `team.last_active_player` (o
/// caso é a desistência); 422 `team.member_invalid` se ele não é do time.
pub async fn leave(
    conn: &mut PgConnection,
    t: &StoredTournament,
    team: i64,
    user: i64,
) -> Result<Departure, ApiError> {
    let team = lock_in_play(conn, t, team).await?;
    take_out(conn, t, &team, user, RemovalDestination::Dropped, user).await
}

/// Tira `player` do time `team` (travado, da chave, sem desistência) para
/// `destination`, sem substituto (`by`: quem tirou). O capitão passa a
/// capitania. 409 `team.last_active_player` para o último jogador do time na
/// comunidade (quem saiu da comunidade sai); 422 `team.member_invalid` para
/// quem não é do time.
async fn take_out(
    conn: &mut PgConnection,
    t: &StoredTournament,
    team: &db::TeamRow,
    player: i64,
    destination: RemovalDestination,
    by: i64,
) -> Result<Departure, ApiError> {
    let players = db::players(conn, t.id).await?;
    let in_team = |p: &&db::Player| p.team_id == Some(team.id);
    let Some(leaving) = players.iter().filter(in_team).find(|p| p.user_id == player) else {
        return Err(ApiError::invalid("team.member_invalid"));
    };
    let teammates: Vec<i64> = players
        .iter()
        .filter(in_team)
        .filter(|p| p.user_id != player && !p.left)
        .map(|p| p.user_id)
        .collect();
    if !leaving.left && teammates.is_empty() {
        return Err(ApiError::conflict("team.last_active_player"));
    }
    let next_captain = db::hand_over(conn, t.id, team.id, player, true).await?;
    match destination {
        RemovalDestination::Reserve => {
            db::set_team(conn, t.id, player, None).await?;
        }
        RemovalDestination::Dropped => db::drop_player(conn, t.id, player, by).await?,
    }
    // O time desfalcado espera a organização (nos dois caminhos: ela tirou,
    // ou ele saiu).
    lineup_changed(conn, t).await?;
    let captain = players.iter().find(|p| p.user_id == team.captain);
    Ok(Departure {
        team: team
            .name
            .clone()
            .or_else(|| captain.map(|c| c.nickname.clone()))
            .unwrap_or_default(),
        target: audit_target(true, team.id, team.name.as_deref(), team.captain),
        nickname: leaving.nickname.clone(),
        active: !leaving.left,
        teammates,
        captain: next_captain.map(|next| captain_passed(player, next)),
    })
}

/// O aviso para quem a organização tirou do time (`team`: o nome dele),
/// levando à seção Times.
async fn notify(
    conn: &mut PgConnection,
    t: &StoredTournament,
    team: String,
    user: i64,
    destination: RemovalDestination,
) -> Result<(), ApiError> {
    let address = t.address();
    let tournament = address.name.clone();
    let kind = match destination {
        RemovalDestination::Reserve => NoticeKind::MovedToReserve { tournament, team },
        RemovalDestination::Dropped => NoticeKind::Dropped { tournament, team },
    };
    let notice = Notice {
        kind,
        path: format!("{}/teams", address.path()),
    };
    outbox::emit(conn, Event::notice([user], notice)).await?;
    Ok(())
}
