//! A área de administração do site (`/admin/...`), só para superadmin
//! (`auth::SuperAdmin`; quem não é recebe o 404 de uma rota que não existe):
//! as comunidades e as contas, só para leitura, e os scanners banidos, com o
//! "tirar o ban" (`scanners::Bans`). O feedback tratado aqui é do domínio
//! `feedback` (`/admin/feedback`). Decisões em `docs/decisions/admin.md`.

mod db;
mod handlers;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::list_admin_tenants))
        .routes(routes!(handlers::list_admin_accounts))
        .routes(routes!(handlers::list_scanner_bans))
        .routes(routes!(handlers::unban_scanner))
}
