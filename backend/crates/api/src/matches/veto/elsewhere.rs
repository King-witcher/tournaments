//! Um "Pronto" por time, e nenhum para quem está jogando. No round robin todas
//! as séries ficam prontas no início, e nada impedia um time de marcar "Pronto"
//! em várias e começar dois vetos ao mesmo tempo. Agora:
//!
//! - o time em jogo noutra série (`progress::playing`) não marca (409
//!   `veto.team_playing`);
//! - marcar numa série tira as marcas do time nas outras ainda sem começar
//!   (a tela confirma antes, com `ready_in`);
//! - o veto que começa, por qualquer caminho, tira as marcas dos dois times nas
//!   outras: quem joga não fica chamando outra série.
//!
//! Fora do round robin cada time tem uma série pronta por vez, e nada disto
//! acha o que tirar. O organizador que força o começo passa por cima.

use engine::core::{Match, MatchId, MatchState, ParticipantId};
use sqlx::PgConnection;

use super::{
    db::{self, NewVetoEvent},
    state::Kind,
};
use crate::{
    matches::{db::MatchRef, key, progress, result::Side, stage::Stage},
    shared::ApiError,
    tournaments::StoredTournament,
};

/// O time não tem série em jogo (fora do round robin, sempre).
pub fn free(stage: &Stage, team: ParticipantId) -> bool {
    !progress::playing(stage).contains(&team)
}

/// 409 `veto.team_playing`: o time tem outra série em jogo.
pub fn require_free(stage: &Stage, team: ParticipantId) -> Result<(), ApiError> {
    if free(stage, team) {
        Ok(())
    } else {
        Err(ApiError::conflict("veto.team_playing"))
    }
}

/// As séries prontas, sem veto começado e fora de `except`, em que alguém do
/// time `team` está com "Pronto" marcado: a partida, os lados, o lado do time e
/// quem marcou.
fn marked(
    stage: &Stage,
    team: ParticipantId,
    except: MatchId,
) -> impl Iterator<Item = (&Match, (ParticipantId, ParticipantId), Side, Vec<i64>)> {
    stage.vetoes.iter().filter_map(move |mv| {
        let m = stage.bracket.get(mv.match_id)?;
        let MatchState::Ready { a, b } = m.state else {
            return None;
        };
        if m.id == except || mv.sides != (a, b) || mv.state.begun() {
            return None;
        }
        let side = if team == a {
            Side::A
        } else if team == b {
            Side::B
        } else {
            return None;
        };
        let who = mv.marked_by(side);
        (!who.is_empty()).then_some((m, (a, b), side, who))
    })
}

/// A série em que o time `team` marcou "Pronto", se não é `except`.
pub fn ready_in(stage: &Stage, team: ParticipantId, except: MatchId) -> Option<MatchId> {
    marked(stage, team, except).map(|(m, ..)| m.id).next()
}

/// Tira as marcas de "Pronto" dos times `teams` nas séries sem veto começado
/// fora de `except`.
pub async fn clear(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    stage: &Stage,
    teams: &[ParticipantId],
    except: MatchId,
) -> Result<(), ApiError> {
    for &team in teams {
        for (m, sides, side, who) in marked(stage, team, except) {
            let local = key::format(m.id);
            let at = MatchRef {
                tenant: tournament.tenant,
                tournament: tournament.id,
                stage: stage.number,
                key: &local,
            };
            for actor in who {
                let event = NewVetoEvent::new(Kind::Unready, None, Some(side), Some(actor));
                db::insert(conn, &at, sides, &event).await?;
            }
        }
    }
    Ok(())
}
