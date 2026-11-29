//! O time desfalcado: um time da chave, no TDM em andamento e sem
//! desistência, com menos jogadores ativos (no time e na comunidade) que o
//! tamanho espera a organização, que põe alguém no lugar ou o mantém assim
//! ("Manter desfalcado", `keep_shorthanded`). A pendência é derivada do estado
//! (`/me/organizing`); a marca `teams.shorthanded_since` só diz que a
//! organização já foi avisada, para o aviso sair uma vez por desfalque.
//!
//! Quem muda o elenco de um time em andamento (substituição, tirar do time,
//! saída e volta à comunidade, desistência, reserva que entra ou sai, o
//! torneio que encerra, reabre ou desfaz o início) chama `lineup_changed` na
//! transação dele, que acerta as marcas, avisa o desfalque novo, marca como
//! lido o aviso do que acabou e recarrega a home da organização.
//!
//! O time sem série a jogar (eliminado, ou com tudo jogado na fase e sem
//! fase seguinte por vir) não espera ninguém: quem sabe é a chave, e
//! `matches` grava a marca `teams.bracket_done_at` quando ela muda
//! (`bracket_done_changed`), na transação que muda a chave, para a pendência e
//! o aviso não precisarem refazê-la.

use axum::{extract::State, http::StatusCode};
use sqlx::PgConnection;

use super::{
    db,
    roster::in_play,
    team::{StoredTeam, audit_target},
    types::TeamPath,
};
use crate::{
    AppState,
    audit::{self, Action},
    notifications::{self, ActionNotice, Resolved},
    outbox::{self, Event, Notice, NoticeKind},
    shared::{ApiError, ErrorBody, PathParams},
    tenants::{self, Organizer, TenantId, TenantMember},
    tournaments::{self, StoredTournament},
};

/// O que vale para um time agora, pelo elenco e pelo que a organização
/// manteve antes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shortage {
    /// Espera a organização.
    pending: bool,
    /// Os ativos mantidos: subir (alguém entrou) sobe junto, para quem sair
    /// depois voltar a esperar; o time completo ou fora de jogo zera.
    kept: Option<i16>,
}

/// `done`: o time não tem série a jogar agora (eliminado, ou com tudo jogado
/// na fase). Não espera ninguém, e o mantido fica para quando ele voltar a
/// ter série (a fase seguinte).
fn shortage(in_play: bool, done: bool, active: i64, size: i32, kept: Option<i16>) -> Shortage {
    let active = i16::try_from(active).unwrap_or(i16::MAX);
    if !in_play || i32::from(active) >= size {
        return Shortage {
            pending: false,
            kept: None,
        };
    }
    let kept = kept.map(|k| k.max(active));
    Shortage {
        pending: !done && kept.is_none_or(|k| active < k),
        kept,
    }
}

/// `matches` refez a chave de `tournament`: grava os times de `teams` que
/// ficaram sem série a jogar ou voltaram a ter (`done`, pela chave; só os
/// que mudaram do gravado em `StoredTeam::bracket_done`) e, se algum mudou,
/// reavalia o desfalque (`lineup_changed`). No duelo, nada.
pub async fn bracket_done_changed(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    teams: &[StoredTeam],
    done: impl Fn(&StoredTeam) -> bool,
) -> Result<(), ApiError> {
    if !tournament.setup.teams() {
        return Ok(());
    }
    let (ids, flags): (Vec<i64>, Vec<bool>) = teams
        .iter()
        .filter_map(|t| {
            let now = done(t);
            (now != t.bracket_done).then_some((t.id, now))
        })
        .unzip();
    if ids.is_empty() {
        return Ok(());
    }
    db::save_bracket_done(conn, tournament.id, &ids, &flags).await?;
    lineup_changed(conn, tournament).await
}

/// O elenco de algum time de `tournament` pode ter mudado: acerta as marcas de
/// desfalque, avisa a organização do desfalque novo (`team.shorthanded`), marca
/// como lido o aviso do que acabou e, se algum time espera ou mudou,
/// recarrega a home da organização. Lê o status do banco (quem chama pode ter
/// acabado de encerrar ou desfazer o início). No duelo, nada.
pub async fn lineup_changed(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
) -> Result<(), ApiError> {
    if !tournament.setup.teams() {
        return Ok(());
    }
    let rows = db::lineups(conn, tournament.id).await?;
    let (mut ids, mut pending, mut kept) = (Vec::new(), Vec::new(), Vec::new());
    let mut notify = Vec::new();
    let mut resolved = Vec::new();
    let mut any_pending = false;
    let path = teams_path(tournament);
    for row in &rows {
        let now = shortage(
            row.in_play,
            row.done,
            row.active,
            tournament.setup.team_size,
            row.kept,
        );
        any_pending |= now.pending;
        if now.pending == row.marked && now.kept == row.kept {
            continue;
        }
        ids.push(row.id);
        pending.push(now.pending);
        kept.push(now.kept);
        if now.pending && !row.marked {
            notify.push(row);
        } else if !now.pending && row.marked {
            resolved.push(
                Resolved::at(path.clone(), &[ActionNotice::TeamShorthanded])
                    .with("team_id", row.id),
            );
        }
    }
    db::save_lineup_marks(conn, tournament.id, &ids, &pending, &kept).await?;
    notifications::resolve(conn, &resolved).await?;
    if !notify.is_empty() {
        let staff = tenants::staff(conn, tournament.tenant).await?;
        let name = tournament.address().name;
        let events = notify.into_iter().map(|row| {
            let notice = Notice {
                kind: NoticeKind::TeamShorthanded {
                    tournament: name.clone(),
                    team: row.name.clone().unwrap_or_else(|| row.captain.clone()),
                    team_id: row.id,
                },
                path: path.clone(),
            };
            Event::notice(staff.iter().copied(), notice)
        });
        outbox::emit_all(conn, events.collect::<Vec<_>>()).await?;
    }
    if any_pending || !ids.is_empty() {
        tenants::organizing_changed(conn, tournament.tenant).await?;
    }
    Ok(())
}

/// `user_id` saiu da comunidade ou voltou a ela: deixa de contar (ou volta a
/// contar) no time e nos reservas de cada TDM em andamento em que está
/// inscrito. Quem chama já gravou a saída ou a volta.
pub async fn member_changed(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: i64,
) -> Result<(), ApiError> {
    for slug in db::playing_in(conn, tenant, user_id).await? {
        if let Some(t) = tournaments::find(conn, tenant, &slug, None).await? {
            lineup_changed(conn, &t).await?;
        }
    }
    Ok(())
}

/// A seção Times do torneio, aonde levam o aviso e a pendência.
fn teams_path(tournament: &StoredTournament) -> String {
    format!("{}/teams", tournament.address().path())
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}/shorthanded",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time"),
    ),
    responses(
        (status = NO_CONTENT, description = "\"Manter desfalcado\": o time da chave com menos jogadores ativos que o tamanho deixa de esperar a organização e joga assim. Se ele perder mais alguém, volta a esperar; completo, a escolha se desfaz"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, team.not_in_bracket, team.withdrawn (desistiu), team.not_shorthanded (completo, ou já mantido assim)"),
    )
)]
pub async fn keep_shorthanded(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TeamPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let (tournament, team) = in_play(&mut tx, &member, &path).await?;
    let row = db::lineups(&mut tx, tournament.id)
        .await?
        .into_iter()
        .find(|r| r.id == team.id)
        .ok_or_else(ApiError::internal)?;
    let size = tournament.setup.team_size;
    if !shortage(row.in_play, row.done, row.active, size, row.kept).pending {
        return Err(ApiError::conflict("team.not_shorthanded"));
    }
    let active = i16::try_from(row.active).unwrap_or(i16::MAX);
    // Manter com os ativos de agora; `lineup_changed` tira a marca e o aviso.
    db::save_lineup_marks(&mut tx, tournament.id, &[team.id], &[true], &[Some(active)]).await?;
    lineup_changed(&mut tx, &tournament).await?;
    let target = audit_target(true, team.id, team.name.as_deref(), team.captain);
    let entry = tournament
        .audit_by(Action::TeamShorthandedKept, member.user.id)
        .target(target)
        .detail("players", active);
    audit::record(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_teams_wait_until_kept() {
        assert_eq!(
            shortage(true, false, 2, 3, None),
            Shortage {
                pending: true,
                kept: None
            }
        );
        // Mantido com 2: não espera; perdendo mais um, espera de novo.
        assert!(!shortage(true, false, 2, 3, Some(2)).pending);
        assert!(shortage(true, false, 1, 3, Some(2)).pending);
    }

    #[test]
    fn kept_follows_who_comes_in() {
        // Mantido com 1 de 4, entrou um: 2 vale como mantido, e sair um
        // depois volta a esperar.
        let now = shortage(true, false, 2, 4, Some(1));
        assert_eq!(
            now,
            Shortage {
                pending: false,
                kept: Some(2)
            }
        );
        assert!(shortage(true, false, 1, 4, now.kept).pending);
    }

    #[test]
    fn complete_or_out_of_play_clears() {
        let clear = Shortage {
            pending: false,
            kept: None,
        };
        assert_eq!(shortage(true, false, 3, 3, Some(2)), clear);
        assert_eq!(shortage(false, false, 1, 3, Some(1)), clear);
        assert_eq!(shortage(false, false, 1, 3, None), clear);
    }

    #[test]
    fn without_series_left_nobody_waits_and_kept_stays() {
        // Eliminado desfalcado: não espera; o mantido fica para a fase
        // seguinte, se ele voltar a ter série.
        assert!(!shortage(true, true, 1, 3, None).pending);
        assert_eq!(
            shortage(true, true, 1, 3, Some(2)),
            Shortage {
                pending: false,
                kept: Some(2)
            }
        );
    }
}
