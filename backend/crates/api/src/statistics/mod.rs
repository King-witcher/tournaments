//! Estatísticas de mapas, campeões, jogadores e séries, contadas das partidas
//! gravadas: da comunidade (uma modalidade por vez: os pools mudam), do
//! torneio (ou de uma fase) e de um membro (a aba dele, que `members` serve
//! por `member`: a da comunidade com ele como filtro de jogador). Os filtros
//! de jogador (ou time), mapa e campeão se combinam e valem para a resposta
//! inteira; o que não vale no escopo é ignorado. Só leitura e sem cache: lê os
//! mapas confirmados com a escalação, as séries decididas, o histórico do
//! veto, as correções de campeão e os pools (`db`) e conta em memória
//! (`tally`, pura); `report` junta os dois e os nomes para cada resposta. Lê
//! o banco direto, como `ratings`, sem chamar `matches` (só o `MatchKey`,
//! para o código público da partida); usa `ratings` (o rating antes de cada
//! série), `tournaments` (quem vê o torneio), `teams` (os times para escolher
//! e os dos destaques) e `tenants` (os nomes das pessoas).

mod db;
mod handlers;
mod report;
mod tally;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use report::{Asked, member};
pub use types::{MemberStatistics, MemberStatisticsQuery};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::tenant_statistics))
        .routes(routes!(handlers::tournament_statistics))
}
