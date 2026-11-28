use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::CookieJar;
use chrono::DateTime;

use super::{
    db,
    types::{
        AccountEmailBody, AccountEmailSent, AccountPath, AdminAccountPage, AdminQuery,
        AdminTenantPage, ImpersonationBody, NewAccount, NewAccountBody, ScannerBan, ScannerBanPage,
        ScannerQuery, UnbanBody,
    },
};
use crate::{
    AppState,
    audit::{self, Action, Entry, Target, TargetType},
    auth::{self, AdminSignup, SuperAdmin},
    shared::{ApiError, ErrorBody, JsonBody, Locale, PathParams, QueryParams},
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
    post,
    path = "/admin/accounts",
    tag = "admin",
    request_body = NewAccountBody,
    responses(
        (status = CREATED, body = NewAccount, description = "Conta criada com o email já confirmado e a senha como login, sem mandar nada ao email (que pode ser inventado) e sem o aceite dos Termos de uso. Quem criou não entra nela"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin"),
        (status = CONFLICT, body = ErrorBody, description = "auth.email_taken"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.display_name_invalid, auth.password_invalid, email.invalid (só o formato; domínio descartável passa), request.invalid_body"),
    )
)]
pub async fn create_admin_account(
    State(state): State<AppState>,
    SuperAdmin(admin): SuperAdmin,
    JsonBody(body): JsonBody<NewAccountBody>,
) -> Result<(StatusCode, Json<NewAccount>), ApiError> {
    let signup = AdminSignup {
        display_name: body.display_name,
        email: body.email,
        password: body.password,
        locale: body.locale.unwrap_or(Locale::Pt),
    };
    let (user_id, email) = auth::create_account_by_admin(&state, admin.id, signup).await?;
    Ok((StatusCode::CREATED, Json(NewAccount { user_id, email })))
}

#[utoipa::path(
    post,
    path = "/admin/accounts/{user_id}/email",
    tag = "admin",
    params(("user_id" = i64, Path, description = "Id da conta")),
    request_body = AccountEmailBody,
    responses(
        (status = ACCEPTED, body = AccountEmailSent, description = "Link mandado ao endereço (vale 24 horas; um novo derruba o anterior). Aberto, o endereço passa a ser o email da conta, no lugar do de antes, se havia, e quem abriu entra nela. A conta não muda até lá"),
        (status = NOT_FOUND, body = ErrorBody, description = "admin.account_not_found; sem corpo, quem pede não é superadmin"),
        (status = CONFLICT, body = ErrorBody, description = "admin.account_deleted, auth.email_unchanged (já é o email da conta), auth.email_taken (é o email de outra conta)"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "email.too_soon {seconds}"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "email.unavailable (teto de envios do dia)"),
        (status = BAD_GATEWAY, body = ErrorBody, description = "email.send_failed (o link não fica valendo)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "email.invalid, email.disposable, request.invalid_body"),
    )
)]
pub async fn grant_account_email(
    State(state): State<AppState>,
    SuperAdmin(admin): SuperAdmin,
    PathParams(path): PathParams<AccountPath>,
    JsonBody(body): JsonBody<AccountEmailBody>,
) -> Result<(StatusCode, Json<AccountEmailSent>), ApiError> {
    let email = auth::grant_email(&state, admin.id, path.user_id, &body.email).await?;
    Ok((StatusCode::ACCEPTED, Json(AccountEmailSent { email })))
}

#[utoipa::path(
    post,
    path = "/admin/accounts/{user_id}/impersonation",
    tag = "admin",
    params(("user_id" = i64, Path, description = "Id da conta")),
    request_body = ImpersonationBody,
    responses(
        (status = NO_CONTENT, description = "A sessão de quem pede passa a ser a da conta por 60 minutos (só ver, ou também agir com `write`), até `DELETE /auth/impersonation`. Nesse tempo, a administração responde 404, e o que só a própria pessoa faz (senha, email, logins, sessões, exclusão, cópia dos dados, Web Push, feedback) é recusado com `auth.impersonation_forbidden`; sem `write`, toda escrita, com `auth.impersonation_read_only`"),
        (status = NOT_FOUND, body = ErrorBody, description = "admin.account_not_found; sem corpo, quem pede não é superadmin (ou já personifica alguém)"),
        (status = CONFLICT, body = ErrorBody, description = "admin.account_deleted, admin.impersonation_self, admin.impersonation_superadmin"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn impersonate_account(
    State(state): State<AppState>,
    SuperAdmin(admin): SuperAdmin,
    jar: CookieJar,
    PathParams(path): PathParams<AccountPath>,
    JsonBody(body): JsonBody<ImpersonationBody>,
) -> Result<StatusCode, ApiError> {
    auth::impersonate(&state, &jar, admin.id, path.user_id, body.write).await?;
    Ok(StatusCode::NO_CONTENT)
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
    admin: SuperAdmin,
    JsonBody(body): JsonBody<UnbanBody>,
) -> Result<StatusCode, ApiError> {
    let bucket = body.ip.trim();
    if state.bans.unban_bucket(bucket).await? {
        // O ban mora na memória e no Redis, fora da transação do banco.
        let entry = Entry::by(Action::ScannerUnbanned, admin.0.id).target(Target::new(
            TargetType::Scanner,
            None,
            bucket,
        ));
        audit::record(&mut *state.db.acquire().await?, entry).await?;
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::not_found("scanners.not_banned"))
    }
}
