//! A cópia dos dados da conta (`GET /me/export`, `CurrentUser`): um ZIP,
//! montado na hora e enviado em fluxo, com tudo o que o banco guarda sobre a
//! pessoa (conta, logins sem a senha, sessões, registro de auditoria,
//! comunidades, rating, torneios, séries, partidas, veto, capturas de tela,
//! chamados, feedback, quem enviou cada arquivo e de onde, notificações, push
//! e salas de veto) e as imagens que ela enviou e ainda existem. Dentro dele,
//! no idioma da conta: o LEIA-ME, o `conta.txt`, uma planilha CSV por
//! assunto, as imagens em pastas e o `dados.json`.
//!
//! Lê direto as tabelas dos outros domínios, só leitura e numa transação
//! (`db`); `file.rs` monta os dados (`types`), e `archive/` faz deles o ZIP,
//! lendo as imagens dos dois buckets (`shared::Storage`). É a terceira
//! exceção à regra de a API só devolver códigos, com os emails e os avisos
//! do Discord: os textos do ZIP ficam em `archive/lang.rs`, `sheets/` e
//! `text.rs`. As sessões vêm da memória, por `auth::open_sessions`.
//!
//! Limites: 5 por hora por conta (`state.limits`), duas cópias ao mesmo
//! tempo no site e uma por conta (`running`), e os tetos de imagens de
//! `archive::LIMITS`. O pedido que vem de uma página de outro site e o HEAD
//! são recusados antes de tudo (`handlers`).
//! Cada cópia vai ao registro (`account.data_exported`). Fica acima de todos
//! os domínios de dados; ninguém depende dele. Decisões em
//! `docs/decisions/legal.md`, "Cópia dos dados".

mod archive;
mod db;
mod file;
mod handlers;
mod running;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use running::{MAX_RUNNING, Running};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(handlers::export_my_data))
}
