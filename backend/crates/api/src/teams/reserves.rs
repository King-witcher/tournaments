//! Reservas depois do início, no TDM em andamento: um membro ativo fora dos
//! times entra como reserva pelo botão (`join_reserve`, se o torneio deixa:
//! `reserve_signup`, com a inscrição aberta) ou pela organização
//! (`add_reserve`, sempre). A inscrição nova não tem time nem check-in e não
//! conta nas vagas; quem saiu do torneio volta limpando a saída. O reserva
//! sai sozinho (`leave_reserve`): depois do início a inscrição não se apaga,
//! então ele sai do torneio (`dropped`), como quem a organização tira do time.

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgConnection;

use super::{
    db,
    formation::formation,
    lineup::lineup_changed,
    types::{AddReserve, TeamFormation},
};
use crate::{
    AppState,
    audit::{self, Action, Target},
    shared::{ApiError, ErrorBody, JsonBody, PathParams},
    tenants::{Organizer, TenantId, TenantMember},
    tournaments::{self, Admission, StoredTournament, TournamentPath, TournamentStatus},
};

const NOT_FOUND: ApiError = ApiError::not_found("tournament.not_found");

/// Como a entrada terminou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entered {
    /// Já era reserva: nada muda.
    Already,
    /// Inscrito agora, sem time.
    New,
    /// Tinha saído do torneio e voltou.
    Returned,
}

/// O torneio TDM em andamento: 409 `tournament.not_tdm` e
/// `tournament.not_in_progress`.
fn in_progress(tournament: &StoredTournament) -> Result<(), ApiError> {
    if !tournament.setup.teams() {
        return Err(ApiError::conflict("tournament.not_tdm"));
    }
    if tournament.status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    Ok(())
}

/// Põe `user_id` de reserva no torneio travado (`added_by`: a organização).
/// 409 `team.player_in_team` para quem joga num time (também o que desistiu);
/// 404 `member.not_found` para quem não é membro ativo.
async fn enter(
    conn: &mut PgConnection,
    member_tenant: TenantId,
    tournament: &StoredTournament,
    user_id: i64,
    added_by: Option<i64>,
) -> Result<Entered, ApiError> {
    let players = db::players(conn, tournament.id).await?;
    match players.iter().find(|p| p.user_id == user_id) {
        Some(p) if p.team_id.is_some() => Err(ApiError::conflict("team.player_in_team")),
        Some(p) if p.left => Err(ApiError::not_found("member.not_found")),
        Some(p) if p.dropped => {
            db::undrop(conn, tournament.id, user_id).await?;
            Ok(Entered::Returned)
        }
        Some(_) => Ok(Entered::Already),
        None => {
            if !db::insert_reserve(conn, member_tenant, tournament.id, user_id, added_by).await? {
                return Err(ApiError::not_found("member.not_found"));
            }
            Ok(Entered::New)
        }
    }
}

/// Depois de entrar: o registro, a página e a pendência da organização (que
/// diz quantos reservas há).
async fn entered(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    user_id: i64,
    entered: Entered,
    action: Action,
    by: i64,
) -> Result<(), ApiError> {
    if entered == Entered::Already {
        return Ok(());
    }
    let mut entry = tournament
        .audit_by(action, by)
        .target(Target::user(user_id));
    if entered == Entered::Returned {
        entry = entry.detail("returned", true);
    }
    audit::record(conn, entry).await?;
    tournaments::changed(conn, tournament.id).await?;
    lineup_changed(conn, tournament).await
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/reserve",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Com o TDM em andamento, quem vê entra como reserva (também se já era): inscrito sem time nem check-in, fora das vagas; quem tinha saído do torneio volta. Entra num time só por uma substituição da organização"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, tournament.invite_only (só pelo link ou pela organização), tournament.reserves_closed (o torneio não deixa entrar como reserva pelo botão), team.player_in_team (já joga num time)"),
    )
)]
pub async fn join_reserve(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let tournament =
        tournaments::find_visible_for_update(&mut tx, &member, &path.tournament).await?;
    in_progress(&tournament)?;
    if tournament.admission == Admission::InviteOnly {
        return Err(ApiError::conflict("tournament.invite_only"));
    }
    if !tournament.reserve_signup {
        return Err(ApiError::conflict("tournament.reserves_closed"));
    }
    let user = member.user.id;
    let done = enter(&mut tx, member.tenant, &tournament, user, None).await?;
    let action = Action::ParticipantReserveJoined;
    entered(&mut tx, &tournament, user, done, action, user).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/tenants/{slug}/tournaments/{tournament}/reserve",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Quem vê, reserva do TDM em andamento, sai do torneio: continua inscrito como histórico, fora dos reservas e de toda substituição. Volta pelo botão de entrar como reserva ou pela organização"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, participant.not_reserve (não é reserva: fora do torneio, num time ou já saiu)"),
    )
)]
pub async fn leave_reserve(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let tournament =
        tournaments::find_visible_for_update(&mut tx, &member, &path.tournament).await?;
    in_progress(&tournament)?;
    let user = member.user.id;
    let players = db::players(&mut tx, tournament.id).await?;
    let reserve = players
        .iter()
        .any(|p| p.user_id == user && p.team_id.is_none() && !p.dropped);
    if !reserve {
        return Err(ApiError::conflict("participant.not_reserve"));
    }
    db::drop_player(&mut tx, tournament.id, user, user).await?;
    let entry = tournament
        .audit_by(Action::ParticipantReserveLeft, user)
        .target(Target::user(user));
    audit::record(&mut tx, entry).await?;
    tournaments::changed(&mut tx, tournament.id).await?;
    lineup_changed(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/reserves",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    request_body = AddReserve,
    responses(
        (status = OK, body = TeamFormation, description = "Com o TDM em andamento, a organização põe um membro ativo de reserva (com a entrada pelo botão desligada também): o não inscrito entra sem time nem check-in, fora das vagas; quem tinha saído do torneio volta"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, member.not_found (não é membro ativo)"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, team.player_in_team (já joga num time), participant.already_registered (já é reserva)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn add_reserve(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TournamentPath>,
    JsonBody(body): JsonBody<AddReserve>,
) -> Result<Json<TeamFormation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let tournament = tournaments::find_for_update(&mut tx, member.tenant, &path.tournament, None)
        .await?
        .ok_or(NOT_FOUND)?;
    in_progress(&tournament)?;
    let by = member.user.id;
    let done = enter(&mut tx, member.tenant, &tournament, body.user_id, Some(by)).await?;
    if done == Entered::Already {
        return Err(ApiError::conflict("participant.already_registered"));
    }
    let action = Action::ParticipantReserveAdded;
    entered(&mut tx, &tournament, body.user_id, done, action, by).await?;
    let formation = formation(&mut tx, &tournament).await?;
    tx.commit().await?;
    Ok(Json(formation))
}
