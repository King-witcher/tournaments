//! Registro de auditoria, a leitura (a gravação é o `audit`, embaixo de
//! `auth`): a atividade da própria conta (`GET /me/activity`, os `account.*`
//! de que ela é o alvo, com IP e navegador), o registro da comunidade para a
//! organização (`GET /tenants/{slug}/audit`, `TenantMember<Organizer>`, os
//! eventos com o escopo dela, que nunca são de conta), o de um torneio dela,
//! também para a organização (`GET /tenants/{slug}/tournaments/{tournament}/audit`,
//! o torneio achado por `tournaments::find` no tenant do extractor e a query
//! com as duas colunas) e tudo para o superadmin (`GET /admin/audit`).
//! Filtros por pessoa (quem agiu ou o alvo), ação (código ou domínio), torneio
//! e datas; 25 por página, por cursor (`cursor`: data e id do último; só
//! posição, o escopo é sempre o da query). O nome das pessoas é lido na hora
//! (`db`), também o das pessoas e dos times citados pelo id em `details` e
//! `changes` (`cited`), que a página traz à parte. Fica acima de `tenants` e
//! `tournaments`; ninguém depende dele.
//! Decisões em `docs/decisions/audit.md`.

mod cited;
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
        .routes(routes!(handlers::tournament_audit))
        .routes(routes!(handlers::admin_audit))
}
