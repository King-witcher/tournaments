//! A cópia dos dados da conta (`GET /me/export`, `CurrentUser`): um arquivo
//! JSON, baixado na hora, com tudo o que o banco guarda sobre a pessoa (conta,
//! logins sem a senha, sessões, registro de auditoria, comunidades, rating,
//! torneios, séries, partidas, veto, capturas de tela, chamados, feedback,
//! quem enviou cada arquivo e de onde, notificações, push e salas de veto). Lê direto as tabelas dos outros
//! domínios, só leitura e numa transação (`db`); o arquivo é montado em
//! `file.rs` (imagens como link, a frase e o nome no idioma da conta). As
//! sessões vêm da memória, por `auth::open_sessions`. Limite de 5 por hora por
//! conta, em memória, e cada cópia vai ao registro (`account.data_exported`).
//! Fica acima de todos os domínios de dados; ninguém depende dele. Decisões em
//! `docs/decisions/legal.md`, "Cópia dos dados".

mod db;
mod file;
mod handlers;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(handlers::export_my_data))
}
