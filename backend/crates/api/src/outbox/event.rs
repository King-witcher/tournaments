//! O que vai para o outbox: o aviso de mudança (quem precisa recarregar o
//! quê, nunca o dado) e os avisos para pessoas, com código, parâmetros e o
//! caminho, nunca texto. Gravado como jsonb e lido pelo despachante, então
//! mudar o serde daqui pede cuidado com as linhas que ainda não saíram (as
//! que ele não entende, ele descarta com log).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// A comunidade mudou: membros, papéis, apelidos, link de convite ou a lista de
    /// torneios. Só o slug.
    Tenant { tenant: String },
    /// O torneio mudou; `match` quando foi numa partida.
    Tournament {
        tenant: String,
        tournament: String,
        #[serde(rename = "match")]
        match_key: Option<String>,
    },
    /// O endereço mudou: o da comunidade `tenant` para `to` ou, com
    /// `tournament`, o desse torneio dela para `to`. Quem assinava passa a
    /// assinar o novo, e as abas vão para ele.
    Moved {
        tenant: String,
        tournament: Option<String>,
        to: String,
    },
    /// "Seus torneios" destas pessoas mudou.
    Me { users: Vec<i64> },
    /// `user` saiu ou foi removido da comunidade: perde as assinaturas dela.
    AccessLost { user: i64, tenant: String },
    /// Sessões de `user` encerradas (o id público, 16 caracteres do hash): os
    /// sockets delas fecham.
    SessionsEnded { user: i64, sessions: Vec<String> },
    /// Aviso para pessoas, pelo WebSocket e pelo Web Push (e guardado no
    /// sininho de cada uma pelo despachante).
    Notice { users: Vec<i64>, notice: Notice },
    /// `user` leu notificações (numa aba ou noutro aparelho): `count` é quantas
    /// ainda faltam, para as outras abas.
    Unread { user: i64, count: i64 },
    /// Aviso só para o canal do Discord da comunidade (ninguém o recebe no
    /// site nem no Web Push).
    Announce { announce: Announce },
}

impl Event {
    /// "Seus torneios" de `users` mudou (sem repetir, em ordem: o mesmo
    /// conjunto dá o mesmo evento, que entra uma vez por transação).
    pub fn me(users: impl IntoIterator<Item = i64>) -> Self {
        Self::Me {
            users: sorted(users),
        }
    }

    pub fn notice(users: impl IntoIterator<Item = i64>, notice: Notice) -> Self {
        Self::Notice {
            users: sorted(users),
            notice,
        }
    }

    /// Evento sem destinatário, que não precisa sair.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Me { users } | Self::Notice { users, .. } => users.is_empty(),
            Self::SessionsEnded { sessions, .. } => sessions.is_empty(),
            _ => false,
        }
    }
}

fn sorted(users: impl IntoIterator<Item = i64>) -> Vec<i64> {
    let mut users: Vec<i64> = users.into_iter().collect();
    users.sort_unstable();
    users.dedup();
    users
}

/// Aviso para uma pessoa: o front traduz `code` com `params` e leva a `path`.
/// É também o corpo do Web Push, com o `locale` da inscrição ao lado.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    #[serde(flatten)]
    pub kind: NoticeKind,
    /// Caminho no site, sem o idioma (ex.: `/quake-br/copa/matches/wb-1-1`).
    #[schema(example = "/quake-br/copa/matches/wb-1-1")]
    pub path: String,
}

/// Código do aviso e os parâmetros dele. `tournament` é o nome do torneio no
/// idioma original; `match`, a partida (`wb-1-3`); `opponent` e `player`,
/// apelidos na comunidade.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "code", content = "params")]
pub enum NoticeKind {
    /// O check-in abriu (para os inscritos).
    #[serde(rename = "check_in.opened")]
    CheckInOpened { tournament: String },
    /// O check-in da fase `stage` (2 em diante) abriu: quem joga por um time
    /// candidato confirma a presença dele (para os jogadores dos candidatos).
    #[serde(rename = "stage.check_in_opened")]
    StageCheckInOpened { tournament: String, stage: i16 },
    /// A partida tem os dois lados e pode ser jogada (para os dois).
    #[serde(rename = "match.ready")]
    MatchReady {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        opponent: String,
    },
    /// O adversário enviou um mapa; sem resposta até `confirm_by`, ele
    /// confirma sozinho.
    #[serde(rename = "match.game_reported")]
    GameReported {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        game: i16,
        opponent: String,
        confirm_by: DateTime<Utc>,
    },
    /// Um mapa foi contestado e ninguém resolveu a tempo: espera a organização
    /// (para organizers e owner).
    #[serde(rename = "match.game_contested")]
    GameContested {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        game: i16,
        /// Quem contestou.
        player: String,
    },
    /// Um mapa foi contestado e quem recebe pode aceitar (para o capitão do time
    /// adversário de quem contestou, na hora).
    #[serde(rename = "match.contest_received")]
    ContestReceived {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        game: i16,
        /// Quem contestou.
        player: String,
    },
    /// A contestação foi aceita, e o mapa ficou com o resultado que o capitão
    /// adversário deu (para quem contestou).
    #[serde(rename = "match.contest_accepted")]
    ContestAccepted {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        game: i16,
        /// O capitão que aceitou.
        player: String,
    },
    /// O adversário está pronto para o veto e espera quem recebe.
    #[serde(rename = "match.opponent_ready")]
    OpponentReady {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        opponent: String,
    },
    /// O veto da partida começou (para os dois).
    #[serde(rename = "match.veto_started")]
    VetoStarted {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        opponent: String,
    },
    /// Os picks por jogador da partida `game` abriram (para os jogadores dos
    /// dois times).
    #[serde(rename = "match.team_pick_open")]
    TeamPickOpen {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        game: i16,
    },
    /// As séries da fase acabaram com um empate na classificação que espera a
    /// decisão da organização (para organizers e owner, uma vez, quando a fase
    /// passa a esperar).
    #[serde(rename = "tournament.tie_pending")]
    TiePending { tournament: String },
    /// O jogador `player` desistiu do torneio em andamento, pelo site (duelo;
    /// para organizers e owner).
    #[serde(rename = "tournament.player_withdrew")]
    PlayerWithdrew { tournament: String, player: String },
    /// O capitão `captain` desistiu do torneio em andamento pelo time `team`
    /// inteiro (TDM; para organizers e owner). O nome do time sem nome é o
    /// apelido do capitão, como em `opponent`.
    #[serde(rename = "tournament.team_withdrew")]
    TeamWithdrew {
        tournament: String,
        team: String,
        captain: String,
    },
    /// O jogador `player` saiu do time `team` e do torneio em andamento,
    /// pelo site (TDM; para organizers e owner que não são do time). O time
    /// segue desfalcado; sem nome, o apelido do capitão de antes.
    #[serde(rename = "tournament.player_left_team")]
    PlayerLeftTeam {
        tournament: String,
        team: String,
        player: String,
    },
    /// O colega `player` saiu do time de quem recebe e do torneio em
    /// andamento, pelo site (TDM): o time segue desfalcado.
    #[serde(rename = "team.teammate_left")]
    TeammateLeft { tournament: String, player: String },
    /// A organização tirou quem recebe do time `team` no torneio em
    /// andamento, e ele ficou de reserva (pode voltar numa substituição).
    #[serde(rename = "team.moved_to_reserve")]
    MovedToReserve { tournament: String, team: String },
    /// A organização tirou quem recebe do time `team` no torneio em
    /// andamento, e ele saiu do torneio (não é reserva).
    #[serde(rename = "team.dropped")]
    Dropped { tournament: String, team: String },
    /// A organização levou quem recebe de outro time para o time `team` no
    /// torneio em andamento (substituição ou junção de times).
    #[serde(rename = "team.moved")]
    TeamMoved { tournament: String, team: String },
    /// O time `team` (id `team_id`) da chave ficou com menos jogadores ativos
    /// que o tamanho, no torneio em andamento (para organizers e owner, uma
    /// vez por desfalque). O nome do time sem nome é o apelido do capitão.
    #[serde(rename = "team.shorthanded")]
    TeamShorthanded {
        tournament: String,
        team: String,
        team_id: i64,
    },
    /// O torneio terminou e quem recebe venceu (duelo).
    #[serde(rename = "tournament.won")]
    TournamentWon { tournament: String },
    /// O torneio terminou e o time `team` de quem recebe venceu (TDM).
    #[serde(rename = "tournament.team_won")]
    TournamentTeamWon { tournament: String, team: String },
    /// O torneio terminou e quem recebe não venceu: quem foi o campeão
    /// (`champion`, apelido ou nome do time) e a posição dele, já pronta para
    /// o texto (`5`, ou `5–8` numa faixa de empate da eliminação).
    #[serde(rename = "tournament.placed")]
    TournamentPlaced {
        tournament: String,
        champion: String,
        position: String,
    },
    /// `player` abriu o chamado `ticket` (o número no torneio), com o título
    /// `title` (para a organização, menos quem abriu).
    #[serde(rename = "ticket.opened")]
    TicketOpened {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// Quem abriu o chamado (`player`) escreveu nele (para quem assumiu ou,
    /// sem ninguém, para a organização).
    #[serde(rename = "ticket.author_replied")]
    TicketAuthorReplied {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// `player`, da organização, respondeu o chamado (para quem abriu).
    #[serde(rename = "ticket.staff_replied")]
    TicketStaffReplied {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// `player`, da organização, fechou o chamado (para quem abriu).
    #[serde(rename = "ticket.closed")]
    TicketClosed {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// Quem abriu o chamado (`player`) o reabriu (para quem assumiu ou, sem
    /// ninguém, para a organização).
    #[serde(rename = "ticket.author_reopened")]
    TicketAuthorReopened {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// `player`, da organização, reabriu o chamado (para quem abriu).
    #[serde(rename = "ticket.reopened")]
    TicketReopened {
        tournament: String,
        ticket: i32,
        title: String,
        player: String,
    },
    /// A comunidade `tenant` (o nome) vai ser excluída em `deletes_at` (para
    /// o owner, uma vez, na véspera).
    #[serde(rename = "tenant.deletion_due")]
    TenantDeletionDue {
        tenant: String,
        deletes_at: DateTime<Utc>,
    },
}

/// Aviso que só vai para o canal do Discord da comunidade: o torneio começou,
/// terminou ou uma série foi decidida ou empatou. Mesma forma de `Notice` (código,
/// parâmetros, caminho), mas fora do OpenAPI e do front: nenhuma pessoa o
/// recebe. O caminho começa pelo slug da comunidade e o do torneio.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Announce {
    #[serde(flatten)]
    pub kind: AnnounceKind,
    pub path: String,
}

/// Quem ficou em cada lugar do pódio.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub rank: u32,
    /// Apelido na comunidade.
    pub player: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "code", content = "params")]
pub enum AnnounceKind {
    /// A chave foi gerada.
    #[serde(rename = "tournament.started")]
    TournamentStarted { tournament: String },
    /// A fase `stage` (2 em diante) começou: a chave dela foi gerada.
    #[serde(rename = "stage.started")]
    StageStarted { tournament: String, stage: i16 },
    /// A última partida acabou; `podium` na ordem da classificação.
    #[serde(rename = "tournament.finished")]
    TournamentFinished {
        tournament: String,
        podium: Vec<Placement>,
    },
    /// Uma série foi decidida (ou corrigida); `score` em mapas ganhos, se
    /// houve placar.
    #[serde(rename = "match.series_decided")]
    SeriesDecided {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        winner: String,
        loser: String,
        score: Option<String>,
    },
    /// Uma série par empatou: os dois lados e o placar. Sai pelo mesmo interruptor
    /// de `match.series_decided`.
    #[serde(rename = "match.series_drawn")]
    SeriesDrawn {
        tournament: String,
        #[serde(rename = "match")]
        match_key: String,
        side_a: String,
        side_b: String,
        score: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_stored_shape_is_fixed() {
        let ready = Event::notice(
            [3, 1, 3],
            Notice {
                kind: NoticeKind::MatchReady {
                    tournament: "Copa".into(),
                    match_key: "wb-1-1".into(),
                    opponent: "Bia".into(),
                },
                path: "/quake-br/copa/matches/wb-1-1".into(),
            },
        );
        assert_eq!(
            serde_json::to_value(&ready).unwrap(),
            json!({
                "kind": "notice",
                "users": [1, 3],
                "notice": {
                    "code": "match.ready",
                    "params": { "tournament": "Copa", "match": "wb-1-1", "opponent": "Bia" },
                    "path": "/quake-br/copa/matches/wb-1-1"
                }
            })
        );
        let changed = Event::Tournament {
            tenant: "quake-br".into(),
            tournament: "copa".into(),
            match_key: None,
        };
        let value = json!({ "kind": "tournament", "tenant": "quake-br", "tournament": "copa", "match": null });
        assert_eq!(serde_json::to_value(&changed).unwrap(), value);
        assert_eq!(serde_json::from_value::<Event>(value).unwrap(), changed);
    }

    #[test]
    fn events_without_anyone_are_empty() {
        assert!(Event::me([]).is_empty());
        assert!(!Event::me([1]).is_empty());
        assert!(!Event::Tenant { tenant: "x".into() }.is_empty());
    }
}
