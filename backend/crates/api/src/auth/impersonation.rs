//! Personificação: o superadmin vê o site como outra conta, por até uma hora,
//! só para ver (`write` falso) ou também para agir. A sessão continua dele
//! (`StoredSession::impersonation`): voltar só tira a marca, e a marca vencida
//! já não vale (a sessão volta sozinha a ser dele). Decisões em
//! `docs/decisions/admin.md`, "Ver como e entrar como".
//!
//! O middleware `impersonation_guard`, na frente de todas as rotas, faz o que
//! nenhum domínio precisa saber: recusa o que mudaria alguma coisa no modo de
//! leitura e, nos dois modos, o que só a própria pessoa faz (`OWN_ONLY`), e
//! põe o superadmin em volta do pedido para todo evento de auditoria gravá-lo
//! (`audit::as_impersonator`). A administração fecha durante a
//! personificação (`SuperAdmin`).

use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use chrono::{TimeDelta, Utc};

use super::{
    CurrentUser, current_user::ImpersonationInfo, db, handlers::sessions_ended_in,
    kv::Impersonation, session::session_id,
};
use crate::{
    AppState,
    audit::{self, Action, Entry, Target},
    shared::{ApiError, ErrorBody, token},
};

/// Quanto a personificação dura sem renovar: o bastante para conferir um
/// caso de suporte, e curta para a sessão esquecida voltar sozinha.
pub const IMPERSONATION_MINUTES: i64 = 60;

/// Rotas que valem mesmo no modo de leitura: voltar, sair e limpar o cookie
/// vencido.
const ALWAYS: [(Method, &str); 3] = [
    (Method::DELETE, "/auth/impersonation"),
    (Method::POST, "/auth/logout"),
    (Method::POST, "/auth/sessions/clear-expired"),
];

/// O que só a própria pessoa faz, recusado nos dois modos: o caminho e se
/// vale também para os métodos de leitura. Em `/auth/`, toda escrita (senha,
/// email, logins, sessões, entrar e criar conta); a exclusão da conta; a
/// cópia dos dados; o Web Push (o navegador do superadmin receberia os avisos
/// da pessoa); e o feedback, que chegaria como dela.
const OWN_ONLY: [(&str, bool); 5] = [
    ("/auth/", false),
    ("/me/deletion", true),
    ("/me/export", true),
    ("/push/", false),
    ("/feedback", false),
];

/// O código da recusa do pedido `method` em `path` numa sessão personificada
/// (`write`: no modo de agir), ou `None` se ele passa.
fn refusal(method: &Method, path: &str, write: bool) -> Option<&'static str> {
    if ALWAYS.iter().any(|(m, p)| m == method && *p == path) {
        return None;
    }
    let reads = method.is_safe();
    let own_only = OWN_ONLY
        .iter()
        .any(|(prefix, all)| path.starts_with(prefix) && (*all || !reads));
    if own_only {
        Some("auth.impersonation_forbidden")
    } else if !write && !reads {
        Some("auth.impersonation_read_only")
    } else {
        None
    }
}

/// Na frente de todas as rotas (só memória, sem ida ao banco): sem
/// personificação, o pedido passa como está.
pub async fn impersonation_guard(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let jar = CookieJar::from_headers(request.headers());
    let Some(token) = state.auth.session_token(&jar) else {
        return next.run(request).await;
    };
    let identity = match state.sessions.identity(&token::hash_token(token)).await {
        Ok(identity) => identity,
        Err(err) => return ApiError::from(err).into_response(),
    };
    let Some((owner, as_user)) = identity.and_then(|i| Some((i.owner, i.impersonation?))) else {
        return next.run(request).await;
    };
    if let Some(code) = refusal(request.method(), request.uri().path(), as_user.write) {
        return ApiError::forbidden(code).into_response();
    }
    audit::as_impersonator(owner, next.run(request)).await
}

/// Começa a personificar a conta `user_id` na sessão do cookie de `jar`, do
/// superadmin `admin_id` (a rota da administração). Os sockets da sessão
/// fecham: eram da conta dele.
///
/// Recusas: 404 `admin.account_not_found`, 409 `admin.account_deleted`,
/// `admin.impersonation_self` e `admin.impersonation_superadmin`.
pub async fn impersonate(
    state: &AppState,
    jar: &CookieJar,
    admin_id: i64,
    user_id: i64,
    write: bool,
) -> Result<(), ApiError> {
    if user_id == admin_id {
        return Err(ApiError::conflict("admin.impersonation_self"));
    }
    let (deleted, superadmin) = db::impersonation_target(&state.db, user_id)
        .await?
        .ok_or(ApiError::not_found("admin.account_not_found"))?;
    if deleted {
        return Err(ApiError::conflict("admin.account_deleted"));
    }
    if superadmin {
        return Err(ApiError::conflict("admin.impersonation_superadmin"));
    }
    let hash = jar_hash(state, jar)?;
    let impersonation = Impersonation {
        user_id,
        write,
        until: Utc::now() + TimeDelta::minutes(IMPERSONATION_MINUTES),
    };
    let entry = Entry::by(Action::AdminImpersonationStarted, admin_id)
        .target(Target::user(user_id))
        .detail("write", write);
    // O registro vai antes da sessão mudar, e a sessão, antes do commit: sem
    // sessão, nada fica no registro.
    let mut tx = state.db.begin().await?;
    audit::record(&mut tx, entry).await?;
    sessions_ended_in(&mut tx, admin_id, &[token::hex(&hash)]).await?;
    if !state
        .sessions
        .impersonate(&hash, Some(impersonation))
        .await?
    {
        return Err(ApiError::unauthenticated());
    }
    if let Err(err) = tx.commit().await {
        state.sessions.impersonate(&hash, None).await?;
        return Err(err.into());
    }
    tracing::info!(admin_id, user_id, write, "personificação começou");
    Ok(())
}

#[utoipa::path(
    delete,
    path = "/auth/impersonation",
    tag = "auth",
    responses(
        (status = NO_CONTENT, description = "A sessão volta a ser do superadmin (os sockets dela fecham). Sem personificação, nada muda"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
    )
)]
pub async fn end_impersonation(
    State(state): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
) -> Result<StatusCode, ApiError> {
    let Some(ImpersonationInfo { by, .. }) = user.impersonation else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let hash = jar_hash(&state, &jar)?;
    let entry = Entry::by(Action::AdminImpersonationEnded, by).target(Target::user(user.id));
    let mut tx = state.db.begin().await?;
    audit::record(&mut tx, entry).await?;
    sessions_ended_in(&mut tx, user.id, &[token::hex(&hash)]).await?;
    state.sessions.impersonate(&hash, None).await?;
    tx.commit().await?;
    tracing::info!(
        admin_id = by,
        user_id = user.id,
        session = session_id(&token::hex(&hash)),
        "personificação terminou"
    );
    Ok(StatusCode::NO_CONTENT)
}

fn jar_hash(state: &AppState, jar: &CookieJar) -> Result<[u8; 32], ApiError> {
    state
        .auth
        .session_token(jar)
        .map(token::hash_token)
        .ok_or(ApiError::unauthenticated())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_passes_and_writing_needs_the_write_mode() {
        assert_eq!(refusal(&Method::GET, "/tenants/a/tournaments", false), None);
        assert_eq!(
            refusal(&Method::POST, "/tenants/a/tournaments/b/register", false),
            Some("auth.impersonation_read_only")
        );
        assert_eq!(
            refusal(&Method::POST, "/tenants/a/tournaments/b/register", true),
            None
        );
        assert_eq!(refusal(&Method::OPTIONS, "/me", false), None);
    }

    #[test]
    fn going_back_and_leaving_pass_in_both_modes() {
        for write in [false, true] {
            for (method, path) in &ALWAYS {
                assert_eq!(refusal(method, path, write), None, "{method} {path}");
            }
        }
    }

    #[test]
    fn what_only_the_person_does_is_refused_in_both_modes() {
        for write in [false, true] {
            for (method, path) in [
                (Method::PATCH, "/auth/password"),
                (Method::PUT, "/auth/email"),
                (Method::DELETE, "/auth/discord"),
                (Method::DELETE, "/auth/sessions"),
                (Method::POST, "/me/deletion"),
                (Method::GET, "/me/export"),
                (Method::PUT, "/push/subscriptions"),
                (Method::POST, "/feedback"),
            ] {
                assert_eq!(
                    refusal(&method, path, write),
                    Some("auth.impersonation_forbidden"),
                    "{method} {path}"
                );
            }
        }
        // Ver os logins e as sessões continua.
        assert_eq!(refusal(&Method::GET, "/auth/sessions", false), None);
        assert_eq!(refusal(&Method::GET, "/push/key", false), None);
        // O perfil (nome) é da conta, não do acesso a ela: vale para agir.
        assert_eq!(refusal(&Method::PATCH, "/me", true), None);
    }
}
