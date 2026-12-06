//! Quem deixa um torneio no meio do caminho. Num torneio em andamento, o time
//! desiste (o organizador marca; o capitão desiste por ele, e no duelo o
//! capitão é o próprio jogador; ou o último jogador dele sai da comunidade):
//! continua na chave e cada partida pronta com ele, agora ou depois, vira
//! W.O. para o adversário (`matches::settle_withdrawals`). A desistência pelo
//! capitão avisa a organização. O membro que sai da comunidade também sai das
//! inscrições dos torneios que não começaram; nos encerrados, a inscrição
//! fica como está.

use axum::{extract::State, http::StatusCode};
use chrono::Utc;
use sqlx::PgConnection;

use crate::{
    AppState,
    audit::{self, Action, Actor, Target},
    matches,
    matches::Place,
    outbox::{self, Event, Notice, NoticeKind},
    participants,
    shared::{ApiError, ErrorBody, PathParams},
    teams::{self, StoredTeam, TeamPath},
    tenants::{self, Organizer, TenantId, TenantMember},
    tournaments::{self, StoredTournament, TournamentPath, TournamentStatus},
};

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}/withdrawal",
    tag = "lifecycle",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time (no duelo, o `team_id` do inscrito)"),
    ),
    responses(
        (status = NO_CONTENT, description = "Desistência do time marcada pelo organizador (também se já estava): o time continua na chave e os jogadores na comunidade, e cada partida pronta com ele, agora ou depois, vira W.O. automático para o adversário (com os dois lados fora, para o seed melhor). Envio pendente ou contestado dessas partidas dá lugar ao W.O. Não se desfaz; o organizador ainda pode corrigir resultados"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_in_progress, team.not_in_bracket (time que ficou fora da chave)"),
    )
)]
pub async fn withdraw_team(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TeamPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let locked = tournaments::find_for_update(&mut tx, member.tenant, &path.tournament, None)
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    let t = after_due(&mut tx, locked, None).await?;
    if t.status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    let by = member.user.id;
    let withdrawal = teams::withdraw(&mut tx, t.id, path.team, Some(by))
        .await?
        .ok_or(ApiError::not_found("team.not_found"))?;
    if !withdrawal.in_bracket {
        return Err(ApiError::conflict("team.not_in_bracket"));
    }
    matches::settle_withdrawals(&mut tx, &t).await?;
    if withdrawal.withdrew {
        let (tdm, name) = (t.setup.teams(), withdrawal.name.as_deref());
        let target = teams::audit_target(tdm, path.team, name, withdrawal.captain);
        let entry = t.audit_by(withdrew(tdm), by).target(target);
        audit::record(&mut tx, entry).await?;
    }
    tournaments::changed(&mut tx, t.id).await?;
    teams::lineup_changed(&mut tx, &t).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/withdrawal",
    tag = "lifecycle",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "O time de quem vê desistiu do torneio em andamento (no duelo, ele mesmo; no TDM, o time inteiro, pelo capitão): como a desistência marcada pelo organizador, cada partida pronta com ele vira W.O. e não se desfaz. A organização recebe o aviso `tournament.player_withdrew` ou `tournament.team_withdrew`"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "team.withdrawal_not_captain (no TDM, só o capitão desiste pelo time)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_in_progress, participant.not_registered, participant.not_in_bracket (sem time ou fora da chave), team.withdrawn (já desistiu), participant.not_playing (não tem mais o que jogar: eliminado, campeão, num empate que espera a organização)"),
    )
)]
pub async fn withdraw_self(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
) -> Result<StatusCode, ApiError> {
    let user = member.user.id;
    let mut tx = state.db.begin().await?;
    let locked = tournaments::find_for_update(&mut tx, member.tenant, &path.tournament, Some(user))
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    if locked.status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    if !locked.registered {
        return Err(ApiError::conflict("participant.not_registered"));
    }
    // O lugar na chave depois das confirmações por tempo, que valem antes.
    let place = matches::place_from(&mut tx, &member, locked).await?;
    let t = place.tournament;
    let team = own_team(&mut tx, &t, user).await?;
    still_playing(t.status, place.place)?;
    teams::withdraw(&mut tx, t.id, team.id, Some(user)).await?;
    matches::settle_withdrawals(&mut tx, &t).await?;
    let target = team.audit_target(t.setup.teams());
    let entry = t.audit_by(withdrew(t.setup.teams()), user).target(target);
    audit::record(&mut tx, entry).await?;
    notify_staff(&mut tx, &t, &team, user).await?;
    tournaments::changed(&mut tx, t.id).await?;
    teams::lineup_changed(&mut tx, &t).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A desistência no registro: a do time no TDM, a do jogador no duelo (o
/// time de um).
fn withdrew(teams: bool) -> Action {
    if teams {
        Action::TeamWithdrew
    } else {
        Action::ParticipantWithdrew
    }
}

/// O time de `user` na chave de `t`, se ele pode desistir por ele: o
/// capitão (no duelo, o único jogador), de um time que ainda não desistiu.
async fn own_team(
    conn: &mut PgConnection,
    t: &StoredTournament,
    user: i64,
) -> Result<StoredTeam, ApiError> {
    let team = teams::of_user_in(conn, &[t.id], user)
        .await?
        .pop()
        .and_then(|u| u.team)
        .filter(|team| team.seed.is_some())
        .ok_or(ApiError::conflict("participant.not_in_bracket"))?;
    if team.captain != user {
        return Err(ApiError::forbidden("team.withdrawal_not_captain"));
    }
    if team.withdrawn {
        return Err(ApiError::conflict("team.withdrawn"));
    }
    Ok(team)
}

/// Desistir só muda algo para quem ainda tem o que jogar: na chave, ou entre
/// as fases esperando a seguinte. Eliminado, campeão ou num empate que espera
/// a organização, a colocação já saiu (ou sai da decisão dela).
pub(super) fn still_playing(status: TournamentStatus, place: Place) -> Result<(), ApiError> {
    let playing = matches!(
        place,
        Place::Playing | Place::AwaitingStage | Place::StageCheckIn | Place::Substitute
    );
    if status != TournamentStatus::InProgress {
        return Err(ApiError::conflict("tournament.not_in_progress"));
    }
    if !playing {
        return Err(ApiError::conflict("participant.not_playing"));
    }
    Ok(())
}

/// O aviso da desistência para organizers e owner (menos quem desistiu, se
/// for da organização), com a chave.
async fn notify_staff(
    conn: &mut PgConnection,
    t: &StoredTournament,
    team: &StoredTeam,
    user: i64,
) -> Result<(), ApiError> {
    let address = t.address();
    let tournament = address.name.clone();
    let kind = if t.setup.teams() {
        let captain = team.members.iter().find(|m| m.user_id == user);
        NoticeKind::TeamWithdrew {
            tournament,
            team: team.display_name(),
            captain: captain.map(|m| m.nickname.clone()).unwrap_or_default(),
        }
    } else {
        NoticeKind::PlayerWithdrew {
            tournament,
            player: team.display_name(),
        }
    };
    let notice = Notice {
        kind,
        path: format!("{}/bracket", address.path()),
    };
    let staff = tenants::staff(conn, t.tenant).await?;
    let to = staff.into_iter().filter(|u| *u != user);
    outbox::emit(conn, Event::notice(to, notice)).await?;
    Ok(())
}

/// `user_id` deixa o tenant (`by`: quem removeu; `None`, saiu sozinho): sai
/// das inscrições dos torneios que não começaram e, nos em andamento em que o
/// time dele está na chave, o time desiste se ninguém mais dele fica na
/// comunidade (no duelo, sempre). Trava, na ordem dos ids, todo torneio que a saída
/// pode mudar (também os que não encerraram e em que ele não está, para uma
/// inscrição dele no mesmo instante esperar e ver que ele saiu).
pub async fn leave_tournaments(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: i64,
    by: Option<i64>,
) -> Result<(), ApiError> {
    // No registro, a saída de cada torneio é do sistema (a da comunidade é
    // de quem saiu ou removeu), gravada de uma vez no fim.
    let mut entries = Vec::new();
    for slug in tournaments::slugs_for_member(conn, tenant, user_id).await? {
        let viewer = Some(user_id);
        let Some(t) = tournaments::find_for_update(conn, tenant, &slug, viewer).await? else {
            continue;
        };
        if !t.registered {
            continue;
        }
        if t.status.participants_editable() {
            participants::unregister(conn, t.id, user_id).await?;
            let entry = t.audit(Action::ParticipantUnregistered, Actor::System);
            entries.push(entry.target(Target::user(user_id)));
            tournaments::changed_with(conn, t.id, &[user_id]).await?;
            continue;
        }
        let t = after_due(conn, t, viewer).await?;
        if t.status != TournamentStatus::InProgress {
            continue;
        }
        if let Some(captain) = teams::withdraw_departing(conn, t.id, user_id, by).await? {
            let mut entry = t
                .audit(Action::ParticipantWithdrew, Actor::System)
                .target(Target::user(user_id));
            if let Some(next) = captain {
                entry = entry.detail("captain", teams::captain_passed(user_id, next));
            }
            entries.push(entry);
            matches::settle_withdrawals(conn, &t).await?;
            tournaments::changed(conn, t.id).await?;
        }
    }
    audit::record_all(conn, entries).await?;
    Ok(())
}

/// O torneio travado `t` depois das confirmações por tempo vencidas, que
/// valem antes da desistência (e podem encerrá-lo).
pub(super) async fn after_due(
    conn: &mut PgConnection,
    t: StoredTournament,
    viewer: Option<i64>,
) -> Result<StoredTournament, ApiError> {
    if !matches!(t.status, TournamentStatus::InProgress)
        || matches::apply_due_confirmations(conn, &t, Utc::now()).await? == 0
    {
        return Ok(t);
    }
    tournaments::find(conn, t.tenant, &t.slug, viewer)
        .await?
        .ok_or_else(ApiError::internal)
}
