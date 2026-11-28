//! A conta nova de quem entra por um provedor (Discord, Google). A entrada
//! (`oauth.rs`) não cria conta: se a identidade ainda não tem uma, guarda quem
//! entrou no Redis (`kv::store_provider_signup`) e devolve um token no lugar
//! da sessão (`Entered::NeedsSignup`). A conta só nasce aqui, com o token e os
//! Termos de uso aceitos, e a hora do aceite fica em `users.terms_accepted_at`
//! (`docs/decisions/legal.md`). Quem não aceita não deixa nada no banco.

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;

use super::{
    account_audit::AccountAudit,
    credentials::start_session_in,
    db::{self, ExternalLogin},
    kv,
    types::{OAuthSignedIn, ProviderSignup, ProviderSignupPending},
};
use crate::{
    AppState,
    audit::Action,
    shared::{ApiError, ErrorBody, JsonBody},
};

/// Prazo para aceitar os termos depois de voltar do provedor: o do fluxo do
/// OAuth (`oauth::LINK_FLOW_SECS`), de sobra para ler os dois documentos.
const SIGNUP_SECS: u64 = 10 * 60;

/// O que a entrada por um provedor responde.
pub enum Entered {
    /// 200: a conta existe, e a sessão vai no cookie.
    SignedIn(CookieJar, Json<OAuthSignedIn>),
    /// 202: a identidade ainda não tem conta, e nada foi criado.
    NeedsSignup(Json<ProviderSignupPending>),
}

impl IntoResponse for Entered {
    fn into_response(self) -> Response {
        match self {
            Self::SignedIn(jar, body) => (jar, body).into_response(),
            Self::NeedsSignup(body) => (StatusCode::ACCEPTED, body).into_response(),
        }
    }
}

/// Guarda quem entrou e devolve o token que cria a conta.
pub async fn pending(state: &AppState, login: ExternalLogin) -> Result<Entered, ApiError> {
    let signup_token = kv::store_provider_signup(&state.redis, &login, SIGNUP_SECS).await?;
    Ok(Entered::NeedsSignup(Json(ProviderSignupPending {
        signup_token,
        display_name: login.display_name,
    })))
}

#[utoipa::path(
    post,
    path = "/auth/signup/provider",
    tag = "auth",
    request_body = ProviderSignup,
    responses(
        (status = CREATED, body = OAuthSignedIn, description = "Conta criada com o nome (e, no Discord, o avatar) do provedor, já com a sessão no cookie e `account_created`. Se a mesma identidade ganhou conta desde a entrada, entra nela (`account_created` falso)"),
        (status = GONE, body = ErrorBody, description = "auth.provider_signup_expired (o token passou dos 10 minutos ou já foi usado: entrar pelo provedor de novo)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.terms_required (sem `accept_terms`; o token continua valendo), request.invalid_body"),
    )
)]
pub async fn provider_signup(
    State(state): State<AppState>,
    req: AccountAudit,
    jar: CookieJar,
    JsonBody(body): JsonBody<ProviderSignup>,
) -> Result<(StatusCode, CookieJar, Json<OAuthSignedIn>), ApiError> {
    if !body.accept_terms {
        return Err(ApiError::invalid("auth.terms_required"));
    }
    let login = kv::take_provider_signup(&state.redis, &body.signup_token)
        .await?
        .ok_or(ApiError::gone("auth.provider_signup_expired"))?;
    let method = login.provider.as_str();
    let mut tx = state.db.begin().await?;
    let user = db::create_external_user(&mut tx, &login).await?;
    let created = user.created.then(|| {
        req.event(Action::AccountCreated, user.id)
            .detail("method", method)
    });
    let events = created.into_iter().collect();
    let (jar, Json(signed_in)) =
        start_session_in(&state, tx, &req, jar, user.id, method, events).await?;
    let signed_in = OAuthSignedIn {
        signed_in,
        account_created: user.created,
    };
    Ok((StatusCode::CREATED, jar, Json(signed_in)))
}
