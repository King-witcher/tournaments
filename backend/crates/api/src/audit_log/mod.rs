//! Registro de auditoria, a leitura (a gravação é o `audit`, embaixo de
//! `auth`): a atividade da própria conta (`GET /me/activity`, os `account.*`
//! de que ela é o alvo, com IP e navegador), o registro da comunidade para a
//! organização (`GET /tenants/{slug}/audit`, `TenantMember<Organizer>`, os
//! eventos com o escopo dela, que nunca são de conta) e tudo para o
//! superadmin (`GET /admin/audit`). Filtros por pessoa (quem agiu ou o
//! alvo), ação (código ou domínio), torneio e datas; 25 por página, por
//! cursor (`cursor`: data e id do último). O nome das pessoas é lido na hora
//! (`db`). Fica acima de `tenants` por causa dos extractors; ninguém depende
//! dele. Decisões em `docs/decisions/audit.md`.

mod cursor;
mod db;
mod handlers;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::my_activity))
        .routes(routes!(handlers::tenant_audit))
        .routes(routes!(handlers::admin_audit))
}
