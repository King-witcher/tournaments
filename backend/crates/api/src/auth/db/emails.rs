//! Email da conta (`users.email`): só confirmado e na forma canônica, único.
//! É um jeito de entrar. A conta com senha sempre tem (o banco recusa o
//! contrário).

use sqlx::{PgConnection, PgPool};

use super::{
    logins::{has_identity_except, lock_user},
    passwords::password_login_exists,
};
use crate::shared::ApiError;

/// Conta como os emails a veem: para onde vão e em que idioma.
pub struct AccountContact {
    pub user_id: i64,
    pub email: Option<String>,
    pub locale: String,
}

/// O que o aviso da troca precisa saber.
pub struct EmailSet {
    /// O email de antes.
    pub before: Option<String>,
    pub has_password: bool,
    /// A conta entra pelo Discord ou pelo Google.
    pub has_provider: bool,
}

/// Grava o email confirmado. Em uso por outra conta → 409 `auth.email_taken`.
pub async fn set_email(db: &PgPool, user_id: i64, email: &str) -> Result<EmailSet, ApiError> {
    let mut tx = db.begin().await?;
    lock_user(&mut tx, user_id).await?;
    let before = current_email(&mut tx, user_id).await?;
    write_email(tx, user_id, email, before).await
}

/// Grava o email que a administração pôs na conta, se ela ainda tem o email de
/// quando o link saiu (`expected`) e não foi excluída; senão, `None`, sem mudar
/// nada. Em uso por outra conta → 409 `auth.email_taken`.
pub async fn set_granted_email(
    db: &PgPool,
    user_id: i64,
    email: &str,
    expected: Option<&str>,
) -> Result<Option<EmailSet>, ApiError> {
    let mut tx = db.begin().await?;
    let Some(account) = sqlx::query!(
        r#"select email, deleted_at is not null as "deleted!"
           from users where id = $1 for update"#,
        user_id
    )
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(None);
    };
    if account.deleted || account.email.as_deref() != expected {
        return Ok(None);
    }
    Ok(Some(write_email(tx, user_id, email, account.email).await?))
}

/// O email de uma conta para a administração: `None` se ela não existe;
/// `Some((email, excluída))`.
pub async fn admin_email(
    db: &PgPool,
    user_id: i64,
) -> Result<Option<(Option<String>, bool)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"select email, deleted_at is not null as "deleted!" from users where id = $1"#,
        user_id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|row| (row.email, row.deleted)))
}

/// Grava `email` na conta já travada, que tinha `before`.
async fn write_email(
    mut tx: sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: i64,
    email: &str,
    before: Option<String>,
) -> Result<EmailSet, ApiError> {
    let has_password = password_login_exists(&mut tx, user_id).await?;
    let has_provider = has_identity_except(&mut tx, user_id, None).await?;
    let result = sqlx::query!("update users set email = $2 where id = $1", user_id, email)
        .execute(&mut *tx)
        .await;
    match result {
        Ok(_) => {}
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
            return Err(ApiError::conflict("auth.email_taken"));
        }
        Err(err) => return Err(err.into()),
    }
    tx.commit().await?;
    Ok(EmailSet {
        before,
        has_password,
        has_provider,
    })
}

/// Tira o email da conta e devolve o que saiu (para o aviso). Sem email → 409
/// `auth.no_email`; com senha → 409 `auth.password_needs_email`: ela entra com
/// ele; sem Discord nem Google → 409 `auth.last_login`.
pub async fn remove_email(db: &PgPool, user_id: i64) -> Result<String, ApiError> {
    let mut tx = db.begin().await?;
    lock_user(&mut tx, user_id).await?;
    let email = current_email(&mut tx, user_id)
        .await?
        .ok_or(ApiError::conflict("auth.no_email"))?;
    if password_login_exists(&mut tx, user_id).await? {
        return Err(ApiError::conflict("auth.password_needs_email"));
    }
    if !has_identity_except(&mut tx, user_id, None).await? {
        return Err(ApiError::conflict("auth.last_login"));
    }
    sqlx::query!("update users set email = null where id = $1", user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(email)
}

pub(super) async fn has_email(conn: &mut PgConnection, user_id: i64) -> Result<bool, sqlx::Error> {
    Ok(current_email(conn, user_id).await?.is_some())
}

async fn current_email(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!("select email from users where id = $1", user_id)
        .fetch_one(conn)
        .await
}

/// A conta, para os avisos. `None` se não existe mais.
pub async fn contact_by_id(
    db: &PgPool,
    user_id: i64,
) -> Result<Option<AccountContact>, sqlx::Error> {
    sqlx::query_as!(
        AccountContact,
        "select id as user_id, email, locale from users where id = $1",
        user_id
    )
    .fetch_optional(db)
    .await
}

/// Conta deste email (canônico).
pub async fn contact_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<AccountContact>, sqlx::Error> {
    sqlx::query_as!(
        AccountContact,
        "select id as user_id, email, locale from users where email = $1",
        email
    )
    .fetch_optional(db)
    .await
}
