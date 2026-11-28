//! A área de administração do site (`/admin/...`), só para superadmin
//! (`auth::SuperAdmin`; quem não é recebe o 404 de uma rota que não existe):
//! as comunidades e as contas, para leitura, a conta criada com email e senha
//! (`auth::create_account_by_admin`), o email posto numa conta (o link
//! sai de `auth::grant_email`), o "ver como" e o "entrar como" uma conta
//! (`auth::impersonate`; voltar é `DELETE /auth/impersonation`, já que a
//! administração fecha enquanto isso) e os scanners banidos, com o "tirar o ban"
//! (`scanners::Bans`). O feedback tratado aqui é do domínio
//! `feedback` (`/admin/feedback`). Decisões em `docs/decisions/admin.md`.

mod db;
mod handlers;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::list_admin_tenants))
        .routes(routes!(
            handlers::list_admin_accounts,
            handlers::create_admin_account
        ))
        .routes(routes!(handlers::grant_account_email))
        .routes(routes!(handlers::impersonate_account))
        .routes(routes!(handlers::list_scanner_bans))
        .routes(routes!(handlers::unban_scanner))
}
