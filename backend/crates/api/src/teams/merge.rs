//! Juntar dois times do TDM em andamento: o time com vaga (o que fica na
//! chave) recebe os jogadores escolhidos do outro, e o outro desiste, na
//! mesma transação. Quem não vem continua no time desistido (pode ser
//! trazido depois numa substituição). A rota fica em `lifecycle`, que dá os
//! W.O. da desistência pela chave.

use std::collections::HashSet;

use sqlx::PgConnection;

use super::{
    db,
    roster::{notify_moved, pass_captaincy, playing_team},
    team::{audit_target, captain_passed},
    types::TeamMerge,
};
use crate::{
    audit::{self, Action},
    shared::ApiError,
    tournaments::StoredTournament,
};

/// Junta `body.from` ao time `team` de `t` (o torneio travado, TDM em
/// andamento), por `by` (a organização): os `body.players` vêm para `team`,
/// e `body.from` desiste (`withdraw`). Se o time que fica tem, entre os
/// jogadores, quem saiu da comunidade, os que não cabem com os que chegam
/// saem do time (ficam sem time, como na substituição), na ordem de
/// inscrição. O capitão que sai de `from` passa a capitania; quem vem recebe
/// o aviso `team.moved`; o registro grava `team.merged` (alvo `team`) e a
/// desistência de `from`. Os W.O. ficam com quem chama
/// (`matches::settle_withdrawals`).
///
/// 404 `team.not_found`; 409 os de `in_play` para os dois times e
/// `team.full` (sem vaga, ou mais jogadores que as vagas, com `{max}`); 422
/// `team.merge_invalid` (o outro time é este) e `team.member_invalid`
/// (ninguém, repetido, ou quem não é jogador do outro time na comunidade).
pub async fn merge(
    conn: &mut PgConnection,
    t: &StoredTournament,
    by: i64,
    team: i64,
    body: &TeamMerge,
) -> Result<(), ApiError> {
    let kept = playing_team(conn, t, team).await?;
    if body.from == kept.id {
        return Err(ApiError::invalid("team.merge_invalid"));
    }
    let other = playing_team(conn, t, body.from).await?;
    let players = db::players(conn, t.id).await?;
    let size = usize::try_from(t.setup.team_size).unwrap_or_default();
    let in_kept: Vec<&db::Player> = players
        .iter()
        .filter(|p| p.team_id == Some(kept.id))
        .collect();
    let active = in_kept.iter().filter(|p| !p.left).count();
    let vacancies = size.saturating_sub(active);
    let full =
        || ApiError::conflict("team.full").with_params([("max", i64::from(t.setup.team_size))]);
    if vacancies == 0 {
        return Err(full());
    }
    let unique: HashSet<i64> = body.players.iter().copied().collect();
    let valid = !body.players.is_empty()
        && unique.len() == body.players.len()
        && body.players.iter().all(|user| {
            players
                .iter()
                .any(|p| p.user_id == *user && p.team_id == Some(other.id) && !p.left)
        });
    if !valid {
        return Err(ApiError::invalid("team.member_invalid"));
    }
    if body.players.len() > vacancies {
        return Err(full());
    }

    // Quem saiu da comunidade e não cabe mais: sai do time, o primeiro
    // inscrito antes.
    let excess = (in_kept.len() + body.players.len()).saturating_sub(size);
    let mut captain = None;
    for gone in in_kept.iter().filter(|p| p.left).take(excess) {
        db::set_team(conn, t.id, gone.user_id, None).await?;
        if gone.user_id == kept.captain {
            captain = pass_captaincy(conn, t, kept.id, gone.user_id)
                .await?
                .map(|next| captain_passed(gone.user_id, next));
        }
    }
    // O outro desiste com o capitão de agora, mesmo que ele venha: é ele
    // quem dá o nome ao time sem nome, que não muda mais.
    db::move_to_team(conn, t.id, &body.players, kept.id).await?;
    let withdrawal = db::withdraw(conn, t.id, other.id, Some(by))
        .await?
        .ok_or_else(ApiError::internal)?;

    let target = audit_target(true, kept.id, kept.name.as_deref(), kept.captain);
    let mut merged = t
        .audit_by(Action::TeamMerged, by)
        .target(target)
        .detail("from", other.id)
        .detail("players", &body.players);
    if let Some(captain) = captain {
        merged = merged.detail("captain", captain);
    }
    let name = withdrawal.name.as_deref();
    let withdrew = t.audit_by(Action::TeamWithdrew, by).target(audit_target(
        true,
        other.id,
        name,
        withdrawal.captain,
    ));
    audit::record_all(conn, vec![withdrew, merged]).await?;
    notify_moved(conn, t, kept.id, &body.players).await?;
    Ok(())
}
