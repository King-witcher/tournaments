//! Feedback do site: quem entrou manda, pelo cabeçalho, um título, um texto
//! (opcional) e até 3 imagens (screenshots da tela ou arquivos), com o
//! contexto da página (`context`: o caminho, a comunidade e o torneio dela)
//! e do navegador. As
//! imagens vão ao bucket privado (o dos screenshots, `state.storage`) como os
//! screenshots: o navegador pede a URL assinada (`POST /feedback/uploads`, que
//! grava a imagem pendente e conta o pedido na hora da pessoa), faz o PUT e
//! manda o feedback com os ids, que a API confere por HEAD (`upload`) e anexa
//! na mesma transação, com quem as enviou e de onde no rastro
//! (`audit::record_uploads`, que fica mesmo com a conta excluída). O envio tem
//! limite em memória por pessoa.
//!
//! Os superadmins tratam o feedback em `/admin/feedback` (`admin`): lista,
//! detalhe (com as URLs de leitura assinadas), estado, nota, assumir (só um
//! ganha, no banco) e excluir. Nenhum objeto fica órfão: o banco põe na fila
//! de exclusão toda imagem apagada, e a rotina de hora em hora (`sweep`, do agendador
//! do tempo real) apaga os uploads abandonados e esvazia a fila. Conta
//! excluída: o feedback fica, sem o autor (trigger no banco).

mod admin;
mod context;
mod db;
mod handlers;
mod send;
mod sweep;
mod types;
mod upload;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use sweep::{Sweep, sweep, sweep_due};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::get_feedback_settings))
        .routes(routes!(handlers::create_feedback_upload))
        .routes(routes!(handlers::send_feedback))
        .routes(routes!(admin::list_feedback))
        .routes(routes!(admin::get_feedback, admin::delete_feedback))
        .routes(routes!(admin::set_feedback_status))
        .routes(routes!(admin::set_feedback_note))
        .routes(routes!(admin::mark_feedback_seen))
        .routes(routes!(admin::assign_feedback, admin::release_feedback))
}
