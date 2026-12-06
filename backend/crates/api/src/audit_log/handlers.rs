use std::collections::BTreeMap;

use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgPool;

use super::{
    cited::cited,
    cursor::Cursor,
    db::{self, AdminScope, Filters},
    types::{
        ActivityQuery, AdminAuditQuery, AuditEvent, AuditPage, TenantAuditQuery,
        TournamentAuditQuery,
    },
};
use crate::{
    AppState,
    audit::Action,
    auth::{CurrentUser, SuperAdmin},
    shared::{ApiError, ErrorBody, PathParams, QueryParams},
    tenants::{Organizer, TenantId, TenantMember},
    tournaments::{self, TournamentPath},
};

/// Eventos por página.
const PAGE_SIZE: i64 = 25;

fn invalid_query() -> ApiError {
    ApiError::new(StatusCode::BAD_REQUEST, "request.invalid_query")
}

/// Os filtros conferidos: a ação é um código do catálogo ou um domínio, e o
/// cursor saiu de uma página. Senão, 400 `request.invalid_query`.
fn filters(
    person: Option<i64>,
    action: Option<String>,
    from: Option<chrono::DateTime<chrono::Utc>>,
    to: Option<chrono::DateTime<chrono::Utc>>,
    cursor: Option<String>,
) -> Result<Filters, ApiError> {
    let action = action
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty());
    if let Some(action) = &action
        && Action::from_code(action).is_none()
        && !Action::is_domain(action)
    {
        return Err(invalid_query());
    }
    let cursor = match cursor.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        Some(text) => Some(Cursor::decode(text).ok_or_else(invalid_query)?),
        None => None,
    };
    Ok(Filters {
        person,
        action,
        from,
        to,
        cursor,
    })
}

/// A página: lê uma linha a mais para saber se há a seguinte.
fn page(mut items: Vec<AuditEvent>) -> AuditPage {
    let next_cursor = if items.len() as i64 > PAGE_SIZE {
        items.truncate(PAGE_SIZE as usize);
        items.last().map(|last| {
            Cursor {
                at: last.created_at,
                id: last.id,
            }
            .encode()
        })
    } else {
        None
    };
    AuditPage {
        items,
        next_cursor,
        people: BTreeMap::new(),
        teams: BTreeMap::new(),
    }
}

/// A página com os nomes de agora das pessoas e dos times citados pelo id
/// nos eventos (`cited`; na comunidade, `tenant`, pelo apelido nela): uma
/// query por mapa, nenhuma quando a página não cita ninguém.
async fn named(
    db: &PgPool,
    tenant: Option<TenantId>,
    mut page: AuditPage,
) -> Result<AuditPage, ApiError> {
    let cited = cited(&page.items);
    let people: Vec<i64> = cited.people.into_iter().collect();
    let teams: Vec<i64> = cited.teams.into_iter().collect();
    let (people, teams) = tokio::try_join!(
        db::people(db, tenant, &people),
        db::teams(db, tenant, &teams)
    )?;
    page.people = people;
    page.teams = teams;
    Ok(page)
}

#[utoipa::path(
    get,
    path = "/me/activity",
    tag = "audit",
    params(ActivityQuery),
    responses(
        (status = OK, body = AuditPage, description = "A atividade da conta de quem vê (os `account.*` dela: entradas, senha, email, logins, exclusão), do mais novo, 25 por página, com o IP e o navegador"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query (ação fora do catálogo, cursor que não saiu de uma página, data fora do formato)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn my_activity(
    State(state): State<AppState>,
    user: CurrentUser,
    QueryParams(query): QueryParams<ActivityQuery>,
) -> Result<Json<AuditPage>, ApiError> {
    let filters = filters(None, query.action, query.from, query.to, query.cursor)?;
    let items = db::account(&state.db, user.id, &filters, PAGE_SIZE + 1).await?;
    Ok(Json(page(items)))
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/audit",
    tag = "audit",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        TenantAuditQuery,
    ),
    responses(
        (status = OK, body = AuditPage, description = "O registro da comunidade e dos torneios dela (nunca os eventos de conta), do mais novo, 25 por página, com o apelido de cada pessoa. Vale também com a exclusão agendada"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (abaixo de organizer)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
    )
)]
pub async fn tenant_audit(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    QueryParams(query): QueryParams<TenantAuditQuery>,
) -> Result<Json<AuditPage>, ApiError> {
    let filters = filters(
        query.person,
        query.action,
        query.from,
        query.to,
        query.cursor,
    )?;
    let tournament = query.tournament.as_deref().map(str::trim);
    let items = db::tenant(
        &state.db,
        member.tenant,
        tournament,
        &filters,
        PAGE_SIZE + 1,
    )
    .await?;
    Ok(Json(
        named(&state.db, Some(member.tenant), page(items)).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/tournaments/{tournament}/audit",
    tag = "audit",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        TournamentAuditQuery,
    ),
    responses(
        (status = OK, body = AuditPage, description = "O registro do torneio (o da comunidade com o escopo dele), do mais novo, 25 por página, com o apelido de cada pessoa. Vale também com a exclusão agendada"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (abaixo de organizer)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
    )
)]
pub async fn tournament_audit(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TournamentPath>,
    QueryParams(query): QueryParams<TournamentAuditQuery>,
) -> Result<Json<AuditPage>, ApiError> {
    let filters = filters(
        query.person,
        query.action,
        query.from,
        query.to,
        query.cursor,
    )?;
    // O organizador vê todo torneio da comunidade; o de outra não é achado.
    let found = tournaments::find(
        &mut *state.db.acquire().await?,
        member.tenant,
        &path.tournament,
        None,
    )
    .await?
    .ok_or(ApiError::not_found("tournament.not_found"))?;
    let items = db::tournament(&state.db, member.tenant, found.id, &filters, PAGE_SIZE + 1).await?;
    Ok(Json(
        named(&state.db, Some(member.tenant), page(items)).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/admin/audit",
    tag = "admin",
    params(AdminAuditQuery),
    responses(
        (status = OK, body = AuditPage, description = "Todo o registro do site, do mais novo, 25 por página, com os nomes exibidos, os ids da comunidade e do torneio (também dos que já saíram) e o IP e o navegador dos eventos de conta"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin (ou não entrou)"),
    )
)]
pub async fn admin_audit(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    QueryParams(query): QueryParams<AdminAuditQuery>,
) -> Result<Json<AuditPage>, ApiError> {
    let filters = filters(
        query.person,
        query.action,
        query.from,
        query.to,
        query.cursor,
    )?;
    let scope = AdminScope {
        tenant_slug: query.tenant.as_deref().map(str::trim),
        tenant_id: query.tenant_id,
        tournament_id: query.tournament_id,
    };
    let items = db::admin(&state.db, scope, &filters, PAGE_SIZE + 1).await?;
    Ok(Json(named(&state.db, None, page(items)).await?))
}
