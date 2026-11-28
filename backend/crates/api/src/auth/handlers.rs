use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use sqlx::PgConnection;

use super::{
    CurrentUser,
    account_audit::AccountAudit,
    db,
    session::{SESSION_ID_LEN, session_id},
    types::{LoginMethods, SessionInfo, SessionPath, UpdateMe},
};
use crate::{
    AppState,
    audit::{self, Action, Changes},
    outbox::{self, Event},
    shared::{ApiError, ErrorBody, JsonBody, PathParams, text::clean_text, token},
};

/// Tamanho máximo do nome exibido: o do apelido, que começa com ele (e o do
/// nome do Discord). O nome do Google é cortado nele.
pub(super) const DISPLAY_NAME_MAX: usize = 32;

#[utoipa::path(
    get,
    path = "/me",
    tag = "auth",
    responses(
        (status = OK, body = CurrentUser, description = "Usuário logado"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn me(user: CurrentUser) -> Json<CurrentUser> {
    Json(user)
}

#[utoipa::path(
    patch,
    path = "/me",
    tag = "auth",
    request_body = UpdateMe,
    responses(
        (status = OK, body = CurrentUser, description = "Nome exibido trocado (os apelidos nas comunidades continuam como estão)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.display_name_invalid, request.invalid_body"),
    )
)]
pub async fn update_me(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    JsonBody(body): JsonBody<UpdateMe>,
) -> Result<Json<CurrentUser>, ApiError> {
    let name = clean_text(
        &body.display_name,
        DISPLAY_NAME_MAX,
        "auth.display_name_invalid",
    )?;
    // O mesmo nome não muda nada nem vai ao registro.
    let changes = Changes::new().set("display_name", &user.display_name, &name);
    if !changes.is_empty() {
        let mut tx = state.db.begin().await?;
        db::set_display_name(&mut tx, user.id, &name).await?;
        let entry = req
            .event(Action::AccountProfileChanged, user.id)
            .changes(changes);
        audit::record(&mut tx, entry).await?;
        tx.commit().await?;
    }
    Ok(Json(db::user_by_id(&state.db, user.id).await?))
}

#[utoipa::path(
    get,
    path = "/auth/logins",
    tag = "auth",
    responses(
        (status = OK, body = LoginMethods, description = "Formas de login da conta logada"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn logins(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<Json<LoginMethods>, ApiError> {
    Ok(Json(db::login_methods(&state.db, user.id).await?))
}

#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "auth",
    responses((status = NO_CONTENT, description = "Sessão encerrada (também sem sessão)"))
)]
pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> Result<Response, ApiError> {
    if let Some(current) = state.auth.session_token(&jar) {
        let hash = token::hash_token(current);
        if let Some(user) = state.sessions.end(&hash).await? {
            sessions_ended(&state, user, &[token::hex(&hash)]).await?;
        }
    }
    let jar = jar.remove(state.auth.clear_session_cookie());
    Ok((jar, StatusCode::NO_CONTENT).into_response())
}

#[utoipa::path(
    post,
    path = "/auth/sessions/clear-expired",
    tag = "auth",
    responses((status = NO_CONTENT, description = "Tira o cookie se a sessão dele não vale mais. A sessão que vale fica, com o cookie: o front chama isto depois de um 401, e outra aba pode ter entrado nesse meio tempo"))
)]
pub async fn clear_expired_session(
    State(state): State<AppState>,
    user: Option<CurrentUser>,
    jar: CookieJar,
) -> Response {
    let jar = if user.is_some() {
        jar
    } else {
        jar.remove(state.auth.clear_session_cookie())
    };
    (jar, StatusCode::NO_CONTENT).into_response()
}

/// Sessões de `user` encerradas (hashes em hexadecimal): os sockets delas
/// fecham, pelo outbox.
pub(super) async fn sessions_ended(
    state: &AppState,
    user: i64,
    hashes: &[String],
) -> Result<(), ApiError> {
    sessions_ended_in(&mut *state.db.acquire().await?, user, hashes).await
}

/// Como [`sessions_ended`], na transação de quem chama: quem já segura uma
/// conexão não pede outra ao pool, que é pequeno.
pub(super) async fn sessions_ended_in(
    conn: &mut PgConnection,
    user: i64,
    hashes: &[String],
) -> Result<(), ApiError> {
    let sessions = hashes.iter().map(|h| session_id(h)).collect();
    let event = Event::SessionsEnded { user, sessions };
    outbox::emit(conn, event).await?;
    Ok(())
}

/// A conta encerrou uma sessão pela lista (`all`: todas as outras); sair e as
/// sessões encerradas por outra ação (senha nova, exclusão) não gravam. A
/// sessão fica fora do banco, então o registro vai sozinho, depois dela.
async fn session_revoked(
    state: &AppState,
    req: &AccountAudit,
    user_id: i64,
    all: bool,
) -> Result<(), ApiError> {
    let entry = req
        .event(Action::AccountSessionRevoked, user_id)
        .detail("all", all);
    audit::record(&mut *state.db.acquire().await?, entry).await?;
    Ok(())
}

#[utoipa::path(
    get,
    path = "/auth/sessions",
    tag = "auth",
    responses(
        (status = OK, body = Vec<SessionInfo>, description = "Sessões abertas da conta, da mais nova para a mais antiga"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn sessions(
    State(state): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
) -> Result<Json<Vec<SessionInfo>>, ApiError> {
    Ok(Json(open_sessions(&state, user.id, &jar)))
}

/// As sessões abertas de `user_id`, da mais nova para a mais antiga, com a do
/// cookie de `jar` marcada (a lista da conta e a cópia dos dados).
pub fn open_sessions(state: &AppState, user_id: i64, jar: &CookieJar) -> Vec<SessionInfo> {
    let current = state.auth.current_hash(jar);
    state
        .sessions
        .of_user(user_id)
        .into_iter()
        .map(|s| SessionInfo {
            id: session_id(&s.hash),
            current: current.as_ref() == Some(&s.hash),
            created_at: s.created_at,
            expires_at: s.expires_at(),
            user_agent: s.user_agent,
        })
        .collect()
}

#[utoipa::path(
    delete,
    path = "/auth/sessions",
    tag = "auth",
    responses(
        (status = NO_CONTENT, description = "As outras sessões da conta foram encerradas; a desta requisição continua"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn end_other_sessions(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    jar: CookieJar,
) -> Result<StatusCode, ApiError> {
    let current = state
        .auth
        .session_token(&jar)
        .ok_or(ApiError::unauthenticated())?;
    let keep = token::hash_token(current);
    let ended = state.sessions.end_others(user.id, &keep).await?;
    sessions_ended(&state, user.id, &ended).await?;
    // Sem outra sessão aberta, nada mudou.
    if !ended.is_empty() {
        session_revoked(&state, &req, user.id, true).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/auth/sessions/{id}",
    tag = "auth",
    params(("id" = String, Path, description = "id de GET /auth/sessions")),
    responses(
        (status = NO_CONTENT, description = "Sessão encerrada. Se era a desta requisição, o cookie sai junto, como no logout"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "auth.session_not_found"),
    )
)]
pub async fn end_session(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    jar: CookieJar,
    PathParams(path): PathParams<SessionPath>,
) -> Result<Response, ApiError> {
    let hash = state
        .sessions
        .of_user(user.id)
        .into_iter()
        .map(|s| s.hash)
        .find(|h| path.id.len() == SESSION_ID_LEN && h.starts_with(&path.id))
        .ok_or(ApiError::not_found("auth.session_not_found"))?;
    state.sessions.end_listed(&hash).await?;
    sessions_ended(&state, user.id, std::slice::from_ref(&hash)).await?;
    session_revoked(&state, &req, user.id, false).await?;
    let jar = if state.auth.current_hash(&jar) == Some(hash) {
        jar.remove(state.auth.clear_session_cookie())
    } else {
        jar
    };
    Ok((jar, StatusCode::NO_CONTENT).into_response())
}
