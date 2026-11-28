//! Tirar um jogador do time com o torneio em andamento, sem pôr ninguém no
//! lugar: o time joga desfalcado (sem W.O.) a partir do próximo mapa
//! enviado, e a organização escolhe se quem sai fica de reserva (entra de
//! novo numa substituição) ou sai do torneio (`participants.dropped_at`:
//! inscrito como histórico, fora dos reservas e de todo time). O último
//! jogador do time na comunidade não sai assim: para isso há a desistência.

use axum::{Json, extract::State};
use sqlx::PgConnection;

use super::{
    db,
    formation::formation,
    roster::in_play,
    team::audit_target,
    types::{PlayerRemoval, RemovalDestination, TeamFormation, TeamPath},
};
use crate::{
    AppState,
    audit::{self, Action},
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
    let players = db::players(&mut tx, tournament.id).await?;
    let in_team = |p: &&db::Player| p.team_id == Some(team.id);
    let Some(player) = players
        .iter()
        .filter(in_team)
        .find(|p| p.user_id == body.player)
    else {
        return Err(ApiError::invalid("team.member_invalid"));
    };
    let others_active = players
        .iter()
        .filter(in_team)
        .any(|p| p.user_id != body.player && !p.left);
    if !player.left && !others_active {
        return Err(ApiError::conflict("team.last_active_player"));
    }
    db::hand_over(&mut tx, tournament.id, team.id, body.player, true).await?;
    match body.destination {
        RemovalDestination::Reserve => {
            db::set_team(&mut tx, tournament.id, body.player, None).await?;
        }
        RemovalDestination::Dropped => {
            db::drop_player(&mut tx, tournament.id, body.player, member.user.id).await?;
        }
    }
    let target = audit_target(true, team.id, team.name.as_deref(), team.captain);
    let entry = tournament
        .audit_by(Action::TeamPlayerRemoved, member.user.id)
        .target(target)
        .detail("player", body.player)
        .detail("destination", body.destination);
    audit::record(&mut tx, entry).await?;
    if !player.left {
        // O nome de antes: sem nome, o do capitão que ele conhecia.
        let captain = players.iter().find(|p| p.user_id == team.captain);
        let name = team
            .name
            .clone()
            .or_else(|| captain.map(|c| c.nickname.clone()))
            .unwrap_or_default();
        notify(&mut tx, &tournament, name, body.player, body.destination).await?;
    }
    tournaments::changed(&mut tx, tournament.id).await?;
    let formation = formation(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(Json(formation))
}

/// O aviso para quem saiu do time (`team`: o nome dele; sem nome, o apelido
/// do capitão, como o `opponent` dos avisos), levando à seção Times.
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
