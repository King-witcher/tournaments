//! Chave e resultados, mapa a mapa: ver a chave e uma partida, enviar um
//! mapa, confirmar ou contestar (`report`; o prazo conta de quando o mapa
//! foi liberado, `release`; quem contesta e até quando, também depois de
//! confirmado, `contest`), o capitão adversário aceitar a contestação (`accept`;
//! a organização é avisada depois, se ninguém resolver, pelo agendador,
//! `contest_notice`), e o organizador lançar ou corrigir mapas e dar
//! W.O. na série (`manage`; com o campeão que de fato jogou cada lugar do
//! draft, `played`, que não mexe no veto) ou anular um mapa para ser jogado de novo
//! (`replay`). A série decidida que muda (correção ou contestação tardia) é
//! conferida e gravada em `correction`.
//!
//! Cada mapa da série é enviado e confirmado sozinho (`games`); a série
//! fecha quando os mapas confirmados dão a maioria ou empatam a série par (regra
//! do `engine`, `series::games`), e só a série decidida entra na chave
//! (`result`). A chave
//! (a fase de qualquer formato: eliminação, round robin, suíço ou disputa de
//! posições) nunca é
//! gravada: sai do `replay` do `engine` com a configuração da fase, os times
//! pelo seed, as séries decididas, na ordem em que passaram a valer, e, no
//! suíço, os pareamentos de cada rodada, que ficam gravados (`stage`,
//! `rounds`). Gerar e descartar a chave fica no início e no desfazer do
//! `lifecycle` (`start`, `discard`). Depois de toda mudança, `settle` anula os
//! mapas que ficaram depois da decisão, fecha as séries decididas, dá os W.O.
//! automáticos de quem desistiu ou saiu da comunidade (`withdrawals`), grava
//! o pareamento da rodada seguinte do suíço (`rounds`) e encerra ou reabre o
//! torneio conforme a chave; o pódio e o aviso de quem jogou, ao encerrar,
//! ficam em `finished`. A confirmação por tempo é aplicada ao ler e
//! agir (`due`), e o agendador do tempo real a aplica nos torneios que
//! ninguém leu (`confirm_all_due`). O que
//! muda na chave vai para o outbox pelo `settle` e pelo início (`changes`),
//! com os avisos de partida pronta, mapa enviado e contestado. A desistência,
//! que fica no `lifecycle`, chama `settle_withdrawals`. O lugar de quem vê na
//! chave e a próxima partida dele, para `/me/tournaments`, saem de `place`
//! (`mine`), e onde terminou nos encerrados, de vários torneios numa leitura
//! só, de `final_places`; o de outro inscrito, para o perfil do membro, de
//! `place_of`; o de um time, com as séries dele em todas as fases, para a
//! página do time, de `campaign`. O
//! veto de mapas e campeões de cada partida, entre ela ficar pronta e o envio
//! de cada mapa, fica em `veto` (o relógio dos passos, `VetoClock`, roda no
//! `realtime`). O domínio `screenshots` lê a partida por `slots`; com
//! screenshot obrigatório, o envio do jogador exige um screenshot anexado
//! (`evidence`). No round robin, `progress` diz quem está jogando e qual série
//! sugerir a cada time, sem travar nada. Quem do time pode agir, pela regra do
//! torneio, e quem marca "Pronto" ficam em `acting`, num lugar só. Nas fases
//! de tabela com a organização decidindo o empate do fim, a decisão dela, a
//! marca de espera e o aviso ficam em `ties`. O que a organização faz numa
//! série (lançar, confirmar, corrigir, anular, W.O., desfazer o veto) entra
//! no registro de auditoria pelo `audit_trail` (o alvo e o antes/depois do
//! mapa); o que o jogador faz, não: já fica no histórico da série.
//!
//! Fases ligadas: cada partida é da fase dela (o código público ganha `s<N>-`
//! da fase 2 em diante, `key`), e as ações carregam a fase da partida; a
//! chave e "Seus torneios", a fase atual (a última que começou). A fase 2 em
//! diante nasce com os seeds que o domínio `stages` grava (`start_stage`) e
//! se desfaz sem nada jogado (`discard_stage`); quem é candidato e quem entra
//! (`next_stage`), a classificação final do torneio e a correção recusada na
//! fase anterior depois do início da seguinte ficam em `chain`.

mod accept;
mod acting;
mod actions;
mod announce;
mod audit_trail;
mod campaign;
mod chain;
mod changes;
mod contest;
mod contest_notice;
mod correction;
mod db;
mod detail;
mod due;
mod evidence;
mod finished;
mod games;
mod handlers;
mod history;
mod key;
mod manage;
mod mine;
mod outcome;
mod played;
mod progress;
mod release;
mod replay;
mod report;
mod result;
mod rounds;
mod settle;
mod slots;
mod stage;
mod tasks;
mod ties;
mod types;
pub mod veto;
mod view;
mod withdrawals;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use audit_trail::game_entry as audit_game;
pub use campaign::campaign as team_campaign;
pub use chain::{NextStage, next_stage};
pub use contest_notice::notify_contested;
pub use due::{apply_due_confirmations, confirm_all_due};
pub use finished::announce_finished;
pub use key::MatchKey;
pub use mine::{Place, final_places, final_titles, place, place_from, place_of};
pub use result::Side;
pub use slots::{MatchGames, games as match_games, lock_games as lock_match_games};
pub use stage::{discard, discard_stage, start, start_stage};
pub use types::{NextMatch, TeamSeries};
pub use veto::{VetoClock, VetoPass};
pub use withdrawals::settle as settle_withdrawals;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::get_bracket))
        .routes(routes!(handlers::get_match))
        .routes(routes!(report::report))
        .routes(routes!(report::confirm))
        .routes(routes!(report::contest))
        .routes(routes!(accept::accept_contest))
        .routes(routes!(manage::put_game))
        .routes(routes!(manage::set_result))
        .routes(routes!(ties::decide_tie))
        .routes(routes!(replay::replay))
        .routes(routes!(
            veto::handlers::veto_ready,
            veto::handlers::veto_unready
        ))
        .routes(routes!(veto::handlers::veto_begin))
        .routes(routes!(veto::handlers::veto_step))
        .routes(routes!(veto::handlers::veto_undo))
        .routes(routes!(veto::handlers::veto_undo_request))
        .routes(routes!(veto::handlers::veto_undo_answer))
}
