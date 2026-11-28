//! O email posto pela administração (`admin`), para a conta que ficou sem
//! jeito de entrar, como quando o Discord bloqueia o login, ou cujo dono perdeu
//! a caixa do email de agora. O superadmin digita o endereço, e ele recebe um
//! link que vale 24 horas; o email só vai para a conta quando o link é aberto,
//! o que já entra nela (com a senha nova, se veio, como entrar por email). Um
//! endereço digitado errado não muda nada sem o clique de quem o recebe.
//!
//! O link só vale se a conta ainda tem o email de quando ele saiu: se a pessoa
//! pôs, trocou ou tirou o email nesse meio tempo, a mudança dela fica. O
//! endereço de antes, se havia, recebe o aviso da troca.

use axum::{Json, extract::State};
use axum_extra::extract::CookieJar;

use super::{
    account_audit::AccountAudit,
    credentials::start_session_in,
    db,
    email_change::email_changed,
    email_login::{NewPassword, password_set_by_email, set_new_password, validate_new_password},
    emails::{self, EMAIL_GRANT_TTL_SECS, Notice},
    kv,
    notify::notify,
    password::hash_password,
    types::{EmailLoginLink, SignedIn},
};
use crate::{
    AppState,
    shared::{ApiError, ErrorBody, JsonBody, Locale},
};

/// O `method` no registro do que o link da administração faz: a troca do
/// email, a senha nova e a entrada. Quem agiu é a própria pessoa, ao abrir o
/// link; o pedido do superadmin não muda nada sozinho e não grava.
const METHOD: &str = "email_grant";

/// Manda ao endereço `raw` o link que o põe na conta `user_id`, no lugar de um
/// link anterior, e devolve o endereço na forma canônica. Esperar o provedor de
/// email faz parte: se o envio falha, o link não fica valendo.
///
/// Recusas: 404 `admin.account_not_found`, 409 `admin.account_deleted`,
/// `auth.email_unchanged` e `auth.email_taken` (a administração pode saber quem
/// tem conta), 422 `email.invalid` e `email.disposable`, e as do envio
/// (`email.too_soon`, `email.unavailable`, `email.send_failed`).
pub async fn grant_email(
    state: &AppState,
    admin_id: i64,
    user_id: i64,
    raw: &str,
) -> Result<String, ApiError> {
    let email = state.mail.normalize(raw)?;
    let (current, deleted) = db::admin_email(&state.db, user_id)
        .await?
        .ok_or(ApiError::not_found("admin.account_not_found"))?;
    if deleted {
        return Err(ApiError::conflict("admin.account_deleted"));
    }
    if current.as_deref() == Some(email.as_str()) {
        return Err(ApiError::conflict("auth.email_unchanged"));
    }
    if db::contact_by_email(&state.db, &email).await?.is_some() {
        return Err(ApiError::conflict("auth.email_taken"));
    }
    let account = db::user_by_id(&state.db, user_id).await?;
    let ticket = state.mail.reserve(&state.redis, &email).await?;
    let link = kv::create_email_grant(
        &state.redis,
        user_id,
        &email,
        current.as_deref(),
        EMAIL_GRANT_TTL_SECS,
    )
    .await?;
    let locale = Locale::from_db(&account.locale)?;
    let message = emails::email_grant(
        &state.auth.web_origin,
        locale,
        &email,
        &link,
        &account.display_name,
    );
    if let Err(err) = ticket.send(message).await {
        // O link não chegou: não fica valendo (o de antes já tinha caído).
        kv::cancel_email_grant(&state.redis, user_id).await?;
        return Err(err);
    }
    tracing::info!(admin_id, user_id, "link de email da administração enviado");
    Ok(email)
}

#[utoipa::path(
    post,
    path = "/auth/email/grant/confirm",
    tag = "auth",
    request_body = EmailLoginLink,
    responses(
        (status = OK, body = SignedIn, description = "O email mandado pela administração passa a ser o da conta, e a sessão é criada no cookie. O endereço de antes, se havia, recebe o aviso da troca, e o que estava pendente de entrar por email e de troca de email deixa de valer. Com `password`, a senha da conta passa a ser essa, as outras sessões são encerradas e o email recebe um aviso. Se a exclusão da conta estava agendada, entrar a cancelou"),
        (status = GONE, body = ErrorBody, description = "auth.link_expired (expirou, já foi usado, foi trocado por um mais novo, a conta mudou de email desde o envio ou foi excluída)"),
        (status = CONFLICT, body = ErrorBody, description = "auth.email_taken (outra conta confirmou este email antes; o link foi gasto)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "auth.password_invalid (não gasta o link), request.invalid_body"),
    )
)]
pub async fn confirm_email_grant(
    State(state): State<AppState>,
    req: AccountAudit,
    jar: CookieJar,
    JsonBody(body): JsonBody<EmailLoginLink>,
) -> Result<(CookieJar, Json<SignedIn>), ApiError> {
    validate_new_password(body.password.as_deref())?;
    let expired = || ApiError::gone("auth.link_expired");
    let Some((user_id, grant)) = kv::take_email_grant(&state.redis, &body.token).await? else {
        return Err(expired());
    };
    let hash = match body.password {
        Some(password) => Some(hash_password(password).await?),
        None => None,
    };
    // O email, a senha e a entrada numa transação, e no registro numa ida.
    let mut tx = state.db.begin().await?;
    let saved = db::set_granted_email(&mut tx, user_id, &grant.email, grant.before.as_deref())
        .await?
        .ok_or_else(expired)?;
    // Foram para o email de antes, ou são de quem o tinha.
    kv::cancel_email_login(&state.redis, user_id).await?;
    kv::cancel_email_change(&state.redis, user_id).await?;
    let mut events = vec![email_changed(&req, user_id, saved.before.is_some(), METHOD)];
    if let Some(hash) = &hash {
        let new_password = NewPassword {
            user_id,
            hash,
            method: METHOD,
        };
        events.push(set_new_password(&state, &mut tx, &req, new_password).await?);
    }
    let signed_in = start_session_in(&state, tx, &req, jar, user_id, METHOD, events).await?;
    tracing::info!(user_id, "email da administração confirmado");
    if hash.is_some() {
        password_set_by_email(&state, user_id, &grant.email);
    }
    if let Some(old) = saved.before {
        let notice = Notice::EmailChangedByAdmin {
            old,
            new: grant.email,
            has_provider: saved.has_provider,
        };
        notify(&state, user_id, notice);
    }
    Ok(signed_in)
}
