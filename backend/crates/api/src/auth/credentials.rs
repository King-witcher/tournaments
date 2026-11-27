//! Rotas de email e senha: entrar, e criar, trocar ou remover a senha da conta
//! logada. O cadastro fica em `signup.rs`.

use std::net::IpAddr;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use axum_extra::extract::CookieJar;

use super::{
    CurrentUser,
    attempts::{check_password, confirm_password},
    db,
    email_proof::require_email_proof,
    emails::Notice,
    handlers::sessions_ended,
    kv,
    notify::notify,
    password::{hash_password, is_acceptable, validate_password},
    session::user_agent,
    types::{ChangePassword, Credentials, CurrentPassword, LoginMethods, NewPassword, SignedIn},
};
use crate::{
    AppState,
    audit::{self, Action, Entry, Target},
    shared::{ApiError, ClientIp, ErrorBody, JsonBody, token},
};

#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    request_body = Credentials,
    responses(
        (status = OK, body = SignedIn, description = "Sessão criada no cookie. Se a exclusão da conta estava agendada, entrar a cancelou (`deletion_cancelled`)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.invalid_credentials (email ou senha errados)"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "auth.too_many_attempts {minutes}"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "email.invalid (fora do formato de email; não conta tentativa), request.invalid_body"),
    )
)]
pub async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    jar: CookieJar,
    JsonBody(body): JsonBody<Credentials>,
) -> Result<(CookieJar, Json<SignedIn>), ApiError> {
    let invalid = ApiError::new(StatusCode::UNAUTHORIZED, "auth.invalid_credentials");
    // Fora do formato, a conta não pode existir: nem conta tentativa.
    let email = state.mail.canonical(&body.email)?;
    if !is_acceptable(&body.password) {
        return Err(invalid);
    }

    let found = db::password_login_by_email(&state.db, &email).await?;
    // Sem conta, confere contra um hash fixo: mesmo tempo e mesma contagem.
    let hash = found.as_ref().map(|f| f.password_hash.clone());
    let ok = check_password(&state.password_attempts, &email, hash, body.password).await?;
    match found {
        Some(login) if ok => {
            let sign_in = SignInAudit {
                method: "password",
                ip,
            };
            start_session(&state, &headers, jar, login.user_id, Some(sign_in)).await
        }
        _ => Err(invalid),
    }
}

/// O registro de auditoria de uma entrada (`account.signed_in`): o método
/// (`details.method`) e o IP do pedido.
pub(super) struct SignInAudit {
    pub method: &'static str,
    pub ip: Option<IpAddr>,
}

/// Sessão nova para `user_id`, no cookie, e o usuário para a resposta.
/// Entrar cancela a exclusão da conta, se estava agendada. Com `sign_in`,
/// grava a entrada no registro, na transação do cancelamento; `None`: o
/// caminho ainda não grava.
pub(super) async fn start_session(
    state: &AppState,
    headers: &HeaderMap,
    jar: CookieJar,
    user_id: i64,
    sign_in: Option<SignInAudit>,
) -> Result<(CookieJar, Json<SignedIn>), ApiError> {
    let agent = user_agent(headers);
    let token = state.sessions.create(user_id, agent.as_deref()).await?;
    let mut tx = state.db.begin().await?;
    let deletion_cancelled = db::cancel_deletion(&mut tx, user_id).await?;
    if let Some(SignInAudit { method, ip }) = sign_in {
        let entry = Entry::by(Action::AccountSignedIn, user_id)
            .target(Target::user(user_id))
            .detail("method", method)
            .request(ip, agent);
        audit::record(&mut tx, entry).await?;
    }
    tx.commit().await?;
    let user = db::user_by_id(&state.db, user_id).await?;
    let signed_in = SignedIn {
        user,
        deletion_cancelled,
    };
    Ok((jar.add(state.auth.session_cookie(token)), Json(signed_in)))
}

#[utoipa::path(
    post,
    path = "/auth/password",
    tag = "auth",
    request_body = NewPassword,
    responses(
        (status = CREATED, body = LoginMethods, description = "Senha criada para a conta logada, que passa a entrar também com o email dela e a senha"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "auth.email_proof_required (a conta só entra pelo email, e esta sessão não digitou o código mandado a ele)"),
        (status = CONFLICT, body = ErrorBody, description = "auth.password_exists, auth.email_required (a conta não tem email, que é o login com a senha)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.password_invalid, request.invalid_body"),
    )
)]
pub async fn create_password(
    State(state): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
    JsonBody(body): JsonBody<NewPassword>,
) -> Result<(StatusCode, Json<LoginMethods>), ApiError> {
    validate_password(&body.password)?;
    let methods = db::login_methods(&state.db, user.id).await?;
    require_email_proof(&state, &methods, &jar).await?;
    let hash = hash_password(body.password).await?;
    db::add_password(&state.db, user.id, &hash).await?;
    notify(&state, user.id, Notice::PasswordCreated);
    let methods = db::login_methods(&state.db, user.id).await?;
    Ok((StatusCode::CREATED, Json(methods)))
}

#[utoipa::path(
    patch,
    path = "/auth/password",
    tag = "auth",
    request_body = ChangePassword,
    responses(
        (status = OK, body = LoginMethods, description = "Senha trocada; as outras sessões da conta foram encerradas"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "auth.wrong_password"),
        (status = CONFLICT, body = ErrorBody, description = "auth.no_password"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "auth.too_many_attempts {minutes}"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.password_invalid, request.invalid_body"),
    )
)]
pub async fn change_password(
    State(state): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
    JsonBody(body): JsonBody<ChangePassword>,
) -> Result<Json<LoginMethods>, ApiError> {
    validate_password(&body.password)?;
    confirm_password(&state, user.id, body.current_password, "auth.no_password").await?;

    let hash = hash_password(body.password).await?;
    db::update_password(&state.db, user.id, &hash).await?;
    // Quem sabia a senha antiga sai, e o que ele possa ter pedido (entrar por
    // email, a troca de email) para de valer.
    kv::cancel_email_login(&state.redis, user.id).await?;
    kv::cancel_email_change(&state.redis, user.id).await?;
    if let Some(current) = state.auth.session_token(&jar) {
        let keep = token::hash_token(current);
        let ended = state.sessions.end_others(user.id, &keep).await?;
        sessions_ended(&state, user.id, &ended).await?;
    }
    notify(&state, user.id, Notice::PasswordChanged);
    Ok(Json(db::login_methods(&state.db, user.id).await?))
}

#[utoipa::path(
    delete,
    path = "/auth/password",
    tag = "auth",
    request_body = CurrentPassword,
    responses(
        (status = OK, body = LoginMethods, description = "Senha removida; a conta continua entrando pelo email, que toda conta com senha tem, e pelo que vinculou"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "auth.wrong_password"),
        (status = CONFLICT, body = ErrorBody, description = "auth.no_password"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "auth.too_many_attempts {minutes}"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn remove_password(
    State(state): State<AppState>,
    user: CurrentUser,
    JsonBody(body): JsonBody<CurrentPassword>,
) -> Result<Json<LoginMethods>, ApiError> {
    confirm_password(&state, user.id, body.current_password, "auth.no_password").await?;
    db::remove_password(&state.db, user.id).await?;
    notify(&state, user.id, Notice::PasswordRemoved);
    Ok(Json(db::login_methods(&state.db, user.id).await?))
}
