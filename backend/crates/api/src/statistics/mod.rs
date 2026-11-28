//! Estatísticas de mapas, campeões e séries, contadas das partidas gravadas:
//! da comunidade (uma modalidade por vez: os pools mudam), do torneio (ou de
//! uma fase, com o detalhe de um time) e de um membro (a aba dele, que
//! `members` serve por `member`). Só leitura e sem cache: lê os mapas
//! confirmados, as séries decididas, o histórico do veto e os pools (`db`) e
//! conta em memória (`tally`, pura, com o veto refeito pela pilha do
//! desfazer); `report` junta os dois para cada resposta. Lê o banco direto,
//! como `ratings`, sem chamar `matches`; usa `tournaments` (quem vê o
//! torneio) e `teams` (os times para escolher).

mod db;
mod handlers;
mod report;
mod tally;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use report::member;
pub use types::{MemberStatistics, ModalityQuery};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::tenant_statistics))
        .routes(routes!(handlers::tournament_statistics))
}
