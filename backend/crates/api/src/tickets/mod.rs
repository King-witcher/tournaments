//! Chamados de um torneio: quem joga fala com a organização (denúncia,
//! problema que impede jogar, pedido de saída), sem tipos. Cada chamado tem o
//! número no torneio (#12), o título, o estado (aberto ou fechado), quem
//! assumiu e, quando aberto pelo "Relatar problema" de uma série, a série
//! (que só a organização vê). A conversa começa pela descrição; cada mensagem
//! leva até 4 imagens. Quem vê e faz o quê fica em `policy`; abrir e responder,
//! em `post`; assumir, liberar, fechar e reabrir, em `status`; o que vai ao
//! outbox (a recarga de quem acompanha e os avisos), em `changes`. O que
//! espera a organização (chamado sem ninguém assumido, resposta de quem abriu
//! no chamado assumido) sai em `GET /me/organizing`, que lê as tabelas direto.
//!
//! As imagens vão ao bucket privado como os screenshots: o navegador pede a
//! URL assinada (`POST .../tickets/uploads`, que grava a linha pendente e conta
//! o pedido na hora da pessoa), faz o PUT e manda os ids com a mensagem, que
//! os confere no bucket por HEAD (`images`) e grava quem as enviou, de onde, no
//! rastro (`audit::record_uploads`). A página lê cada imagem pela URL
//! de leitura assinada (`view`). Nenhum objeto fica órfão: o banco põe na fila
//! de exclusão o nome de toda imagem apagada (o torneio e a comunidade
//! excluídos levam as deles), e a rotina diária (`sweep`, chamada pelo
//! agendador do tempo real) apaga os uploads nunca usados e esvazia a fila.
//! Sem o bucket, os chamados vão sem imagens (`GET /tickets/settings`). Fica
//! acima de `matches`, que confere a série.

mod changes;
mod db;
mod handlers;
mod images;
mod policy;
mod post;
mod status;
mod sweep;
mod types;
mod view;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use sweep::{Sweep, sweep, sweep_due};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::get_ticket_settings))
        .routes(routes!(handlers::list_tickets, handlers::create_ticket))
        .routes(routes!(handlers::create_ticket_upload))
        .routes(routes!(handlers::get_ticket))
        .routes(routes!(handlers::post_ticket_message))
        .routes(routes!(handlers::assign_ticket, handlers::release_ticket))
        .routes(routes!(handlers::close_ticket))
        .routes(routes!(handlers::reopen_ticket))
}
