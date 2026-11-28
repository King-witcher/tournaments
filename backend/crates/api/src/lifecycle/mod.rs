//! Ciclo de vida do torneio depois de publicar: abrir e fechar o check-in,
//! iniciar e desfazer o início, todas por
//! `transition::apply`, e quem deixa um torneio no meio do caminho
//! (`withdrawal`: a desistência do time marcada pelo organizador ou pelo
//! capitão, e o membro que sai da comunidade; `team_departure`: o jogador do
//! TDM que sai sozinho do time; `merge`: juntar dois times do TDM, em que o
//! outro desiste). Fica acima de `tournaments`, `participants`,
//! `teams` e `matches` porque iniciar fecha o seeding e gera a chave, e a
//! desistência dá W.O. Também o sorteio dos times do TDM (`draw`) e o rating
//! de cada time congelado no início para o desempate pelo menor rating
//! (`start_rating`), que leem o rating da comunidade. E a rota do PATCH do
//! torneio (o resto em `tournaments::update`): tirar as fases que faltam com
//! a atual terminada encerra o torneio, e o pódio e os avisos saem pela chave
//! (`matches::announce_finished`). Cada transição e desistência entra no
//! registro de auditoria; a saída dos torneios de quem deixa a comunidade,
//! como do sistema (`leave_tournaments`, nos dois caminhos da saída).

mod draw;
mod handlers;
mod merge;
mod start_rating;
mod team_departure;
mod transition;
mod withdrawal;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use withdrawal::leave_tournaments;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::open_check_in, handlers::close_check_in))
        .routes(routes!(handlers::start, handlers::undo_start))
        .routes(routes!(withdrawal::withdraw_team))
        .routes(routes!(withdrawal::withdraw_self))
        .routes(routes!(team_departure::leave_team))
        .routes(routes!(merge::merge_teams))
        .routes(routes!(draw::draw_teams))
        .routes(routes!(handlers::update_tournament))
}
