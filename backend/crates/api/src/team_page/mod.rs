//! A página do time no torneio (`GET .../teams/{team}`, dos modos de time;
//! no duelo o time é a pessoa, e não há página): o time com os jogadores,
//! quem já jogou por ele e saiu, a situação e a colocação no torneio e as
//! séries dele em todas as fases. Junta `teams` (o time e os ex-jogadores),
//! `matches` (o lugar na chave e as séries, `team_campaign`) e
//! `my_tournaments` (a situação, como a de um inscrito), então fica acima
//! deles; a rota de leitura mora aqui porque `teams` fica abaixo de
//! `matches`, como a desistência do time mora em `lifecycle`. As estatísticas
//! do time saem de `statistics` (`?team=`).

mod handlers;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(handlers::get_team_page))
}
