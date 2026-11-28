//! Avisos que pediam uma ação e deixaram de valer sem a pessoa agir (o mapa
//! confirmado pelo prazo, a contestação resolvida pela organização, o veto
//! que acabou, o chamado que outro assumiu): viram lidos, para o sininho não
//! contar o que não espera mais ninguém. Quem age na página do aviso já o lê
//! ao abri-la; isto cobre o resto. Quem muda a situação chama `resolve` na
//! transação dela.
//!
//! Corrida aceita: o aviso só vira linha quando o despachante o publica,
//! depois do commit de quem o emitiu; a situação que se resolve nesse meio
//! (milissegundos) deixa o aviso não lido.

use sqlx::PgConnection;

use super::db;

/// Os códigos dos avisos que pedem uma ação, como ficam gravados.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionNotice {
    CheckInOpened,
    StageCheckInOpened,
    MatchReady,
    OpponentReady,
    VetoStarted,
    TeamPickOpen,
    GameReported,
    ContestReceived,
    GameContested,
    TiePending,
    TeamShorthanded,
    TicketOpened,
    TicketAuthorReplied,
    TicketAuthorReopened,
}

impl ActionNotice {
    /// Os avisos de uma série que não pedem mais nada quando ela é decidida.
    pub const SERIES: &[Self] = &[
        Self::MatchReady,
        Self::OpponentReady,
        Self::VetoStarted,
        Self::TeamPickOpen,
        Self::GameReported,
        Self::ContestReceived,
        Self::GameContested,
    ];

    /// Os de um chamado que a organização atendeu (assumiu, respondeu, fechou).
    pub const TICKET: &[Self] = &[
        Self::TicketOpened,
        Self::TicketAuthorReplied,
        Self::TicketAuthorReopened,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::CheckInOpened => "check_in.opened",
            Self::StageCheckInOpened => "stage.check_in_opened",
            Self::MatchReady => "match.ready",
            Self::OpponentReady => "match.opponent_ready",
            Self::VetoStarted => "match.veto_started",
            Self::TeamPickOpen => "match.team_pick_open",
            Self::GameReported => "match.game_reported",
            Self::ContestReceived => "match.contest_received",
            Self::GameContested => "match.game_contested",
            Self::TiePending => "tournament.tie_pending",
            Self::TeamShorthanded => "team.shorthanded",
            Self::TicketOpened => "ticket.opened",
            Self::TicketAuthorReplied => "ticket.author_replied",
            Self::TicketAuthorReopened => "ticket.author_reopened",
        }
    }
}

/// Uma situação que deixou de valer: os avisos `codes` que levam a `path`.
pub struct Resolved {
    pub path: String,
    pub codes: &'static [ActionNotice],
    /// Só os deste parâmetro: o mapa (`game`) ou a fase (`stage`).
    pub param: Option<(&'static str, i64)>,
    /// Só os destas pessoas (quem fez o check-in); vazio, de todos.
    pub users: Vec<i64>,
}

impl Resolved {
    /// Os avisos `codes` que levam a `path`, de todos.
    pub fn at(path: impl Into<String>, codes: &'static [ActionNotice]) -> Self {
        Self {
            path: path.into(),
            codes,
            param: None,
            users: Vec::new(),
        }
    }

    /// Só os que têm `key` igual a `value` nos parâmetros.
    #[must_use]
    pub fn with(mut self, key: &'static str, value: impl Into<i64>) -> Self {
        self.param = Some((key, value.into()));
        self
    }

    /// Só os de `users`.
    #[must_use]
    pub fn of(mut self, users: impl IntoIterator<Item = i64>) -> Self {
        self.users = users.into_iter().collect();
        self
    }
}

/// Marca como lidos os avisos de `items` e leva a contagem nova a quem mudou
/// (`Event::Unread`). Sem nada, não vai ao banco.
pub async fn resolve(conn: &mut PgConnection, items: &[Resolved]) -> Result<(), sqlx::Error> {
    let mut rows = Rows::default();
    for item in items {
        let users: Vec<Option<i64>> = if item.users.is_empty() {
            vec![None]
        } else {
            item.users.iter().copied().map(Some).collect()
        };
        for code in item.codes {
            for user in &users {
                rows.path.push(item.path.clone());
                rows.code.push(code.code().to_owned());
                rows.key.push(item.param.map(|(key, _)| key.to_owned()));
                rows.value.push(item.param.map(|(_, value)| value));
                rows.user.push(*user);
            }
        }
    }
    if rows.path.is_empty() {
        return Ok(());
    }
    db::mark_resolved(conn, &rows).await
}

/// Uma linha por aviso a marcar, em colunas (o `unnest` da query).
#[derive(Default)]
pub(super) struct Rows {
    pub path: Vec<String>,
    pub code: Vec<String>,
    pub key: Vec<Option<String>>,
    pub value: Vec<Option<i64>>,
    pub user: Vec<Option<i64>>,
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;
    use crate::outbox::NoticeKind;

    /// Os códigos daqui são os do serde do `NoticeKind`.
    #[test]
    fn codes_are_the_stored_ones() {
        let t = || "Copa".to_owned();
        let m = || "wb-1-1".to_owned();
        let p = || "Bia".to_owned();
        let samples = [
            (
                ActionNotice::CheckInOpened,
                NoticeKind::CheckInOpened { tournament: t() },
            ),
            (
                ActionNotice::StageCheckInOpened,
                NoticeKind::StageCheckInOpened {
                    tournament: t(),
                    stage: 2,
                },
            ),
            (
                ActionNotice::MatchReady,
                NoticeKind::MatchReady {
                    tournament: t(),
                    match_key: m(),
                    opponent: p(),
                },
            ),
            (
                ActionNotice::OpponentReady,
                NoticeKind::OpponentReady {
                    tournament: t(),
                    match_key: m(),
                    opponent: p(),
                },
            ),
            (
                ActionNotice::VetoStarted,
                NoticeKind::VetoStarted {
                    tournament: t(),
                    match_key: m(),
                    opponent: p(),
                },
            ),
            (
                ActionNotice::TeamPickOpen,
                NoticeKind::TeamPickOpen {
                    tournament: t(),
                    match_key: m(),
                    game: 1,
                },
            ),
            (
                ActionNotice::GameReported,
                NoticeKind::GameReported {
                    tournament: t(),
                    match_key: m(),
                    game: 1,
                    opponent: p(),
                    confirm_by: Utc::now(),
                },
            ),
            (
                ActionNotice::ContestReceived,
                NoticeKind::ContestReceived {
                    tournament: t(),
                    match_key: m(),
                    game: 1,
                    player: p(),
                },
            ),
            (
                ActionNotice::GameContested,
                NoticeKind::GameContested {
                    tournament: t(),
                    match_key: m(),
                    game: 1,
                    player: p(),
                },
            ),
            (
                ActionNotice::TiePending,
                NoticeKind::TiePending { tournament: t() },
            ),
            (
                ActionNotice::TeamShorthanded,
                NoticeKind::TeamShorthanded {
                    tournament: t(),
                    team: p(),
                    team_id: 1,
                },
            ),
            (
                ActionNotice::TicketOpened,
                NoticeKind::TicketOpened {
                    tournament: t(),
                    ticket: 1,
                    title: t(),
                    player: p(),
                },
            ),
            (
                ActionNotice::TicketAuthorReplied,
                NoticeKind::TicketAuthorReplied {
                    tournament: t(),
                    ticket: 1,
                    title: t(),
                    player: p(),
                },
            ),
            (
                ActionNotice::TicketAuthorReopened,
                NoticeKind::TicketAuthorReopened {
                    tournament: t(),
                    ticket: 1,
                    title: t(),
                    player: p(),
                },
            ),
        ];
        for (notice, kind) in samples {
            let value = serde_json::to_value(&kind).unwrap();
            assert_eq!(value["code"], notice.code(), "{notice:?}");
        }
    }
}
