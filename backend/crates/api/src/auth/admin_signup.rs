//! A conta criada pela administração (`admin`), com nome, email e senha, para
//! quem não quer passar pelo cadastro: nasce com o email confirmado e sem
//! mandar nada a ele, que pode ser inventado. O superadmin entrega a senha à
//! pessoa por outro canal. Os Termos de uso ficam sem aceite (quem criou não
//! foi ela), como nas contas de antes deles.

use super::{
    db::{self, NewPasswordUser},
    handlers::DISPLAY_NAME_MAX,
    password::{hash_password, validate_password},
};
use crate::{
    AppState,
    audit::{self, Action, Entry, Target},
    shared::{ApiError, Locale, text::clean_text},
};

/// O que o superadmin digitou.
pub struct AdminSignup {
    pub display_name: String,
    pub email: String,
    pub password: String,
    pub locale: Locale,
}

/// Cria a conta e devolve o id e o email na forma canônica. O registro de
/// auditoria leva o superadmin como quem agiu (`account.created` com `method`
/// `admin`), sem o IP e o navegador, que seriam os dele no histórico da conta.
///
/// Recusas: 422 `auth.display_name_invalid`, `auth.password_invalid` e
/// `email.invalid` (só o formato: domínio descartável passa, porque nenhum
/// email é mandado), 409 `auth.email_taken`.
pub async fn create_account_by_admin(
    state: &AppState,
    admin_id: i64,
    signup: AdminSignup,
) -> Result<(i64, String), ApiError> {
    let display_name = clean_text(
        &signup.display_name,
        DISPLAY_NAME_MAX,
        "auth.display_name_invalid",
    )?;
    validate_password(&signup.password)?;
    let email = state.mail.canonical(&signup.email)?;
    let password_hash = hash_password(signup.password).await?;
    let user = NewPasswordUser {
        display_name: &display_name,
        email: &email,
        locale: signup.locale,
        password_hash: &password_hash,
        terms_accepted: false,
    };
    let mut tx = state.db.begin().await?;
    let user_id = db::create_password_user(&mut tx, user).await?;
    let created = Entry::by(Action::AccountCreated, admin_id)
        .target(Target::user(user_id))
        .detail("method", "admin");
    audit::record(&mut tx, created).await?;
    tx.commit().await?;
    tracing::info!(admin_id, user_id, "conta criada pela administração");
    Ok((user_id, email))
}
