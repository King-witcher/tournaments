//! Rotas de email e senha: entrar, e criar, trocar ou remover a senha da conta
//! logada. O cadastro fica em `signup.rs`. Aqui também abre a sessão de todo
//! login (`start_session`), que grava a entrada no registro de auditoria.

use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::CookieJar;
use sqlx::{Postgres, Transaction};

use super::{
    CurrentUser,
    account_audit::AccountAudit,
    attempts::{check_password, confirm_password},
    db,
    email_proof::require_email_proof,
    emails::Notice,
    handlers::sessions_ended,
    kv,
    notify::notify,
    password::{hash_password, is_acceptable, validate_password},
    types::{ChangePassword, Credentials, CurrentPassword, LoginMethods, NewPassword, SignedIn},
};
use crate::{
    AppState,
    audit::{self, Action, Entry},
    shared::{ApiError, ErrorBody, JsonBody, token},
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
    req: AccountAudit,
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
        Some(login) if ok => start_session(&state, &req, jar, login.user_id, "password").await,
        found => {
            // A falha só vai ao registro na conta que existe, e dentro do
            // limite de tentativas (o bloqueio responde antes). A ida ao banco
            // acontece igual sem conta: o tempo não diz se ela existe.
            let failed = found.map(|login| req.sign_in_failed(login.user_id));
            audit::record_if(&mut *state.db.acquire().await?, failed).await?;
            Err(invalid)
        }
    }
}

/// Sessão nova para `user_id`, no cookie, e o usuário para a resposta.
/// Entrar cancela a exclusão da conta, se estava agendada. Grava a entrada
/// (`account.signed_in`, com `method` em `details`: `password`, `email_link`,
/// `email_code`, `email_grant`, `discord` ou `google`) e o cancelamento no
/// registro, numa ida, na transação do cancelamento.
pub(super) async fn start_session(
    state: &AppState,
    req: &AccountAudit,
    jar: CookieJar,
    user_id: i64,
    method: &'static str,
) -> Result<(CookieJar, Json<SignedIn>), ApiError> {
    let tx = state.db.begin().await?;
    start_session_in(state, tx, req, jar, user_id, method, Vec::new()).await
}

/// Como [`start_session`], na transação de quem chama, que já gravou o que vem
/// com a entrada (a conta nova, o email, a senha): `events` são os eventos
/// disso, que vão ao registro antes da entrada, na mesma ida. Conta criada
/// agora (`account.created` em `events`) não tem exclusão a cancelar.
pub(super) async fn start_session_in(
    state: &AppState,
    mut tx: Transaction<'_, Postgres>,
    req: &AccountAudit,
    jar: CookieJar,
    user_id: i64,
    method: &'static str,
    mut events: Vec<Entry>,
) -> Result<(CookieJar, Json<SignedIn>), ApiError> {
    let created = events.iter().any(|e| e.action() == Action::AccountCreated);
    let deletion_cancelled = !created && db::cancel_deletion(&mut tx, user_id).await?;
    events.push(
        req.event(Action::AccountSignedIn, user_id)
            .detail("method", method),
    );
    if deletion_cancelled {
        events.push(req.event(Action::AccountDeletionCancelled, user_id));
    }
    audit::record_all(&mut tx, events).await?;
    tx.commit().await?;
    // A sessão só depois do commit: de uma transação desfeita (a conta que
    // não chegou a existir, a senha que não mudou) não fica sessão. Se o
    // Redis falha aqui, o que foi gravado fica e a pessoa entra de novo.
    let token = state
        .sessions
        .create(user_id, req.user_agent.as_deref())
        .await?;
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
    req: AccountAudit,
    jar: CookieJar,
    JsonBody(body): JsonBody<NewPassword>,
) -> Result<(StatusCode, Json<LoginMethods>), ApiError> {
    validate_password(&body.password)?;
    let methods = db::login_methods(&state.db, user.id).await?;
    require_email_proof(&state, &methods, &jar).await?;
    let hash = hash_password(body.password).await?;
    let mut tx = state.db.begin().await?;
    db::add_password(&mut tx, user.id, &hash).await?;
    audit::record(&mut tx, req.event(Action::AccountPasswordSet, user.id)).await?;
    tx.commit().await?;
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
    req: AccountAudit,
    jar: CookieJar,
    JsonBody(body): JsonBody<ChangePassword>,
) -> Result<Json<LoginMethods>, ApiError> {
    validate_password(&body.password)?;
    confirm_password(&state, user.id, body.current_password, "auth.no_password").await?;

    let hash = hash_password(body.password).await?;
    let mut tx = state.db.begin().await?;
    db::update_password(&mut tx, user.id, &hash).await?;
    audit::record(&mut tx, req.event(Action::AccountPasswordChanged, user.id)).await?;
    tx.commit().await?;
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
    req: AccountAudit,
    JsonBody(body): JsonBody<CurrentPassword>,
) -> Result<Json<LoginMethods>, ApiError> {
    confirm_password(&state, user.id, body.current_password, "auth.no_password").await?;
    let mut tx = state.db.begin().await?;
    db::remove_password(&mut tx, user.id).await?;
    audit::record(&mut tx, req.event(Action::AccountPasswordRemoved, user.id)).await?;
    tx.commit().await?;
    notify(&state, user.id, Notice::PasswordRemoved);
    Ok(Json(db::login_methods(&state.db, user.id).await?))
}
