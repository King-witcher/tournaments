//! As transições manuais de status depois de publicar, num lugar só: de onde
//! cada uma sai, para onde vai e o que faz junto. Publicar e voltar para
//! rascunho ficam em `tournaments` (só mexem no torneio). Iniciar congela o
//! rating dos times (`start_rating`) e gera a chave, e desfazer a descarta, com
//! os resultados (`matches::start`, `matches::discard`), apaga o rating
//! congelado e tira as inscrições de quem desistiu ou saiu da comunidade; em
//! andamento ↔ encerrado anda sozinho conforme a chave, em `matches`.
//!
//! ```text
//! com check-in: inscrição ──abrir check-in──▶ check-in ──iniciar──▶ em andamento
//!                         ◀──fechar check-in──         ◀──desfazer──
//! sem check-in: inscrição ──────────────iniciar──────────────────────▶ em andamento
//!                         ◀─────────────desfazer─────────────────────
//! ```
//!
//! Nada aqui anda sozinho: a data de início é só informação. A inscrição fica
//! aberta até o início, também durante o check-in, e fechar o check-in (aberto
//! por engano) não apaga os check-ins feitos.

use chrono::Utc;
use engine::core::ParticipantId;
use sqlx::PgConnection;

use super::start_rating;
use crate::{
    matches,
    notifications::{self, ActionNotice, Resolved},
    participants,
    shared::ApiError,
    teams, tenants,
    tournaments::{self, StoredTournament, TournamentStatus},
};

/// Mínimo de elegíveis para iniciar (a chave precisa de dois lados).
const MIN_TO_START: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    /// Inscrição → check-in.
    OpenCheckIn,
    /// Check-in → inscrição, para quando se abriu por engano. Os check-ins
    /// feitos ficam.
    CloseCheckIn,
    /// Check-in (ou inscrição, sem check-in) → em andamento.
    Start,
    /// Em andamento → check-in (ou inscrição, sem check-in), para quando se
    /// iniciou por engano.
    UndoStart,
}

impl Transition {
    /// O status depois da transição, saindo de `from`. Erros (409):
    /// `tournament.not_registration`, `tournament.check_in_disabled`,
    /// `tournament.check_in_closed`, `tournament.not_published`,
    /// `tournament.check_in_not_open`, `tournament.already_started` e
    /// `tournament.not_in_progress`.
    pub fn target(
        self,
        from: TournamentStatus,
        has_check_in: bool,
    ) -> Result<TournamentStatus, ApiError> {
        use TournamentStatus::*;
        let err = ApiError::conflict;
        match (self, from) {
            (Self::OpenCheckIn, Registration) if has_check_in => Ok(CheckIn),
            (Self::OpenCheckIn, Registration) => Err(err("tournament.check_in_disabled")),
            (Self::OpenCheckIn, _) => Err(err("tournament.not_registration")),
            (Self::CloseCheckIn, CheckIn) => Ok(Registration),
            (Self::CloseCheckIn, _) => Err(err("tournament.check_in_closed")),
            (Self::Start, CheckIn) => Ok(InProgress),
            (Self::Start, Registration) if !has_check_in => Ok(InProgress),
            (Self::Start, Registration) => Err(err("tournament.check_in_not_open")),
            (Self::Start, Draft) => Err(err("tournament.not_published")),
            (Self::Start, InProgress | Finished) => Err(err("tournament.already_started")),
            (Self::UndoStart, InProgress) if has_check_in => Ok(CheckIn),
            (Self::UndoStart, InProgress) => Ok(Registration),
            (Self::UndoStart, _) => Err(err("tournament.not_in_progress")),
        }
    }
}

/// Aplica `transition` ao torneio, que quem chama já travou
/// (`find_for_update`), com o que ela faz junto, e emite a mudança (abrir o
/// check-in também avisa os inscritos; iniciar, os lados das partidas prontas;
/// iniciar na hora de iniciar e desfazer, a home da organização).
pub async fn apply(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    transition: Transition,
) -> Result<(), ApiError> {
    let to = transition.target(tournament.status, tournament.schedule.has_check_in())?;
    let start_was_due = tournament.schedule.start_due(tournament.status, Utc::now());
    match transition {
        Transition::Start => {
            let seeded: Vec<ParticipantId> =
                teams::finalize_seeding(conn, tournament, MIN_TO_START).await?;
            start_rating::freeze(conn, tournament).await?;
            matches::start(conn, tournament, &seeded).await?;
        }
        Transition::UndoStart => {
            matches::discard(conn, tournament).await?;
        }
        Transition::OpenCheckIn | Transition::CloseCheckIn => {}
    }
    tournaments::set_status(conn, tournament.id, to).await?;
    match transition {
        Transition::OpenCheckIn => tournaments::check_in_opened(conn, tournament.id).await?,
        Transition::CloseCheckIn => tournaments::changed(conn, tournament.id).await?,
        Transition::UndoStart => {
            // A mudança sai antes, com os inscritos de agora: "Seus torneios"
            // de quem sai a seguir também muda.
            tournaments::changed(conn, tournament.id).await?;
            // Fora de andamento, o rating do início e a marca de quem ficou sem
            // série saem (iniciar de novo grava o de então), e quem desistiu
            // ou saiu da comunidade sai da inscrição (antes, o banco não
            // deixa: inscrito de torneio iniciado não sai).
            teams::clear_start_marks(conn, tournament.id).await?;
            participants::delete_departed(conn, tournament.id).await?;
            teams::delete_empty_teams(conn, tournament.id).await?;
            // Fora de andamento, nenhum time espera a organização.
            teams::lineup_changed(conn, tournament).await?;
        }
        Transition::Start => {
            tournaments::changed(conn, tournament.id).await?;
        }
    }
    // O que espera a organização: iniciar tira o torneio da hora de iniciar;
    // desfazer apaga os mapas contestados (e ele pode voltar à hora de
    // iniciar, que `changed` já avisa: o evento é o mesmo e entra uma vez).
    let organizing = match transition {
        Transition::Start => start_was_due,
        Transition::UndoStart => true,
        Transition::OpenCheckIn | Transition::CloseCheckIn => false,
    };
    if organizing {
        tenants::organizing_changed(conn, tournament.tenant).await?;
    }
    // O check-in fechou (voltou à inscrição ou o torneio começou): o aviso de
    // check-in aberto não pede mais nada de quem não o fez.
    if matches!(transition, Transition::CloseCheckIn | Transition::Start) {
        let path = tournament.address().path();
        let resolved = [Resolved::at(path, &[ActionNotice::CheckInOpened])];
        notifications::resolve(conn, &resolved).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use TournamentStatus::*;

    const ALL: [TournamentStatus; 5] = [Draft, Registration, CheckIn, InProgress, Finished];

    /// Para onde cada status vai, com e sem check-in (código do erro se não vai).
    fn targets(t: Transition, has_check_in: bool) -> [Result<TournamentStatus, &'static str>; 5] {
        ALL.map(|from| t.target(from, has_check_in).map_err(|e| e.code))
    }

    #[test]
    fn open_check_in() {
        let not = Err("tournament.not_registration");
        assert_eq!(
            targets(Transition::OpenCheckIn, true),
            [not, Ok(CheckIn), not, not, not]
        );
        assert_eq!(
            targets(Transition::OpenCheckIn, false)[1],
            Err("tournament.check_in_disabled")
        );
    }

    #[test]
    fn close_check_in() {
        let not = Err("tournament.check_in_closed");
        assert_eq!(
            targets(Transition::CloseCheckIn, true),
            [not, not, Ok(Registration), not, not]
        );
    }

    #[test]
    fn start_needs_check_in_open_or_no_check_in() {
        let started = Err("tournament.already_started");
        assert_eq!(
            targets(Transition::Start, true),
            [
                Err("tournament.not_published"),
                Err("tournament.check_in_not_open"),
                Ok(InProgress),
                started,
                started
            ]
        );
        assert_eq!(targets(Transition::Start, false)[1], Ok(InProgress));
    }

    #[test]
    fn undo_start_goes_back_to_where_it_started() {
        let not = Err("tournament.not_in_progress");
        assert_eq!(
            targets(Transition::UndoStart, true),
            [not, not, not, Ok(CheckIn), not]
        );
        assert_eq!(targets(Transition::UndoStart, false)[3], Ok(Registration));
    }
}
