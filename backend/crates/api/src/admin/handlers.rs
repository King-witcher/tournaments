use axum::{Json, extract::State, http::StatusCode};
use chrono::DateTime;

use super::{
    db,
    types::{
        AdminAccountPage, AdminQuery, AdminTenantPage, ScannerBan, ScannerBanPage, ScannerQuery,
        UnbanBody,
    },
};
use crate::{
    AppState,
    auth::SuperAdmin,
    shared::{ApiError, ErrorBody, JsonBody, QueryParams},
};

/// Linhas por página das listas.
const PAGE_SIZE: i64 = 25;
/// Caracteres da busca: o resto é cortado.
const MAX_QUERY: usize = 100;

/// A busca limpa (`None` sem nada) e o deslocamento da página. Página abaixo
/// de 1: 400 `request.invalid_query`.
fn search(query: &AdminQuery) -> Result<(Option<String>, i64, i64), ApiError> {
    let page = query.page.unwrap_or(1);
    if page < 1 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "request.invalid_query",
        ));
    }
    let q = query
        .q
        .as_deref()
        .map(|q| q.trim().chars().take(MAX_QUERY).collect::<String>())
        .filter(|q| !q.is_empty());
    Ok((q, page, (page - 1).saturating_mul(PAGE_SIZE)))
}

#[utoipa::path(
    get,
    path = "/admin/tenants",
    tag = "admin",
    params(AdminQuery),
    responses(
        (status = OK, body = AdminTenantPage, description = "Uma página (25) das comunidades do site, da mais nova, com dono, membros ativos, torneios e a exclusão agendada"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin (ou não entrou), como numa rota que não existe"),
    )
)]
pub async fn list_admin_tenants(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    QueryParams(query): QueryParams<AdminQuery>,
) -> Result<Json<AdminTenantPage>, ApiError> {
    let (q, page, offset) = search(&query)?;
    let (items, total) = db::tenants(&state.db, q.as_deref(), PAGE_SIZE, offset).await?;
    Ok(Json(AdminTenantPage {
        total,
        page,
        page_size: PAGE_SIZE,
        items,
    }))
}

#[utoipa::path(
    get,
    path = "/admin/accounts",
    tag = "admin",
    params(AdminQuery),
    responses(
        (status = OK, body = AdminAccountPage, description = "Uma página (25) das contas do site, da mais nova (as excluídas também), com os logins, o email e as comunidades"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin (ou não entrou)"),
    )
)]
pub async fn list_admin_accounts(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    QueryParams(query): QueryParams<AdminQuery>,
) -> Result<Json<AdminAccountPage>, ApiError> {
    let (q, page, offset) = search(&query)?;
    let (items, total) = db::accounts(&state.db, q.as_deref(), PAGE_SIZE, offset).await?;
    Ok(Json(AdminAccountPage {
        total,
        page,
        page_size: PAGE_SIZE,
        items,
    }))
}

#[utoipa::path(
    get,
    path = "/admin/scanners",
    tag = "admin",
    params(ScannerQuery),
    responses(
        (status = OK, body = ScannerBanPage, description = "Uma página (25) dos IPs banidos como scanner agora, do ban mais recente (todo ban dura o mesmo, então é o que acaba por último). Página além do fim: vazia, com o total"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin (ou não entrou)"),
    )
)]
pub async fn list_scanner_bans(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    QueryParams(query): QueryParams<ScannerQuery>,
) -> Result<Json<ScannerBanPage>, ApiError> {
    let page = query.page.unwrap_or(1);
    if page < 1 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "request.invalid_query",
        ));
    }
    // Em memória (até 50 mil): ordenar e cortar aqui custa menos que mandar tudo.
    let mut bans = state.bans.list_until();
    bans.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let total = bans.len() as i64;
    let skip = usize::try_from((page - 1).saturating_mul(PAGE_SIZE)).unwrap_or(usize::MAX);
    let items = bans
        .into_iter()
        .skip(skip)
        .take(PAGE_SIZE as usize)
        .filter_map(|(ip, until)| {
            Some(ScannerBan {
                ip,
                until: DateTime::from_timestamp(until, 0)?,
            })
        })
        .collect();
    Ok(Json(ScannerBanPage {
        total,
        page,
        page_size: PAGE_SIZE,
        items,
    }))
}

#[utoipa::path(
    post,
    path = "/admin/scanners/unban",
    tag = "admin",
    request_body = UnbanBody,
    responses(
        (status = NO_CONTENT, description = "Ban tirado na API; as páginas do front podem barrar o IP por até 5 minutos, até relerem a lista"),
        (status = NOT_FOUND, body = ErrorBody, description = "scanners.not_banned; sem corpo, quem pede não é superadmin"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn unban_scanner(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    JsonBody(body): JsonBody<UnbanBody>,
) -> Result<StatusCode, ApiError> {
    if state.bans.unban_bucket(body.ip.trim()).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::not_found("scanners.not_banned"))
    }
}
