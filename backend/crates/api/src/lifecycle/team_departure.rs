//! O próprio jogador sai do time no TDM em andamento: sai também do torneio
//! (`dropped`, como quando a organização o tira para fora), e o time segue
//! desfalcado, sem W.O., a partir do próximo mapa enviado. Fica em
//! `lifecycle`, ao lado da desistência, porque confere na chave se o time
//! ainda tem o que jogar; a saída em si é `teams::leave_team`. A organização
//! e os colegas que seguem no time recebem o aviso.

use axum::{extract::State, http::StatusCode};
use sqlx::PgConnection;

use super::withdrawal::still_playing;
use crate::{
    AppState,
    audit::{self, Action},
    matches,
    outbox::{self, Event, Notice, NoticeKind},
    shared::{ApiError, ErrorBody, PathParams},
    teams::{self, Departure},
    tenants::{self, TenantMember},
    tournaments::{self, StoredTournament, TournamentPath, TournamentStatus},
};

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/team-departure",
    tag = "lifecycle",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Quem vê sai do time e do torneio TDM em andamento (fica inscrito como histórico, fora dos reservas e de toda substituição; ao desfazer o início, perde a inscrição). O time segue desfalcado, sem W.O., a partir do próximo mapa enviado; se ele era o capitão, a capitania passa ao jogador do time na comunidade inscrito há mais tempo. A organização recebe o aviso `tournament.player_left_team` e os colegas que seguem no time, `team.teammate_left`"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, participant.not_registered, participant.not_in_bracket (sem time, inclusive quem já saiu, ou time fora da chave), team.withdrawn (o time desistiu), participant.not_playing (o time não tem mais o que jogar), team.last_active_player (é o último jogador do time na comunidade: o caso é a desistência)"),
    )
)]
pub async fn leave_team(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
) -> Result<StatusCode, ApiError> {
    let user = member.user.id;
    let mut tx = state.db.begin().await?;
    let locked = tournaments::find_for_update(&mut tx, member.tenant, &path.tournament, Some(user))
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    if !locked.setup.teams() {
        return Err(ApiError::conflict("tournament.not_tdm"));
    }
    if locked.status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    if !locked.registered {
        return Err(ApiError::conflict("participant.not_registered"));
    }
    // O lugar na chave depois das confirmações por tempo, que valem antes.
    let place = matches::place_from(&mut tx, &member, locked).await?;
    let t = place.tournament;
    let team = teams::of_user_in(&mut tx, &[t.id], user)
        .await?
        .pop()
        .and_then(|u| u.team)
        .filter(|team| team.seed.is_some())
        .ok_or(ApiError::conflict("participant.not_in_bracket"))?;
    if team.withdrawn {
        return Err(ApiError::conflict("team.withdrawn"));
    }
    still_playing(t.status, place.place)?;
    let departure = teams::leave_team(&mut tx, &t, team.id, user).await?;
    let mut entry = t
        .audit_by(Action::TeamPlayerLeft, user)
        .target(departure.target.clone());
    if let Some(captain) = &departure.captain {
        entry = entry.detail("captain", captain);
    }
    audit::record(&mut tx, entry).await?;
    notify(&mut tx, &t, &departure, user).await?;
    tournaments::changed(&mut tx, t.id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Os avisos da saída: para a organização (menos quem saiu e os colegas,
/// que recebem o deles) e para os colegas que seguem no time, levando à
/// seção Times.
async fn notify(
    conn: &mut PgConnection,
    t: &StoredTournament,
    departure: &Departure,
    user: i64,
) -> Result<(), ApiError> {
    let address = t.address();
    let path = format!("{}/teams", address.path());
    let tournament = address.name.clone();
    let player = departure.nickname.clone();
    let staff = Notice {
        kind: NoticeKind::PlayerLeftTeam {
            tournament: tournament.clone(),
            team: departure.team.clone(),
            player: player.clone(),
        },
        path: path.clone(),
    };
    let to = tenants::staff(conn, t.tenant)
        .await?
        .into_iter()
        .filter(|u| *u != user && !departure.teammates.contains(u));
    let teammates = Notice {
        kind: NoticeKind::TeammateLeft { tournament, player },
        path,
    };
    let events = [
        Event::notice(to, staff),
        Event::notice(departure.teammates.iter().copied(), teammates),
    ];
    outbox::emit_all(conn, events).await?;
    Ok(())
}
