//! Login com email e senha (`password_credentials`, no máximo um por conta,
//! só com o hash; o email é o da conta): cadastro, criar, trocar, remover e
//! achar pelo email. Tirar a senha nunca deixa a conta sem login: o banco só a
//! aceita com email, e o email entra sozinho.

use sqlx::{PgConnection, PgPool};

use super::{emails::has_email, logins::lock_user};
use crate::{shared::ApiError, shared::Locale};

/// Login com senha de um usuário.
pub struct PasswordLogin {
    pub user_id: i64,
    /// O email da conta, na forma canônica: a chave do limite de tentativas.
    pub email: String,
    pub password_hash: String,
}

/// Conta nova com senha, já com o email confirmado: do cadastro ou criada pela
/// administração.
pub struct NewPasswordUser<'a> {
    pub display_name: &'a str,
    pub email: &'a str,
    pub locale: Locale,
    pub password_hash: &'a str,
    /// A pessoa aceitou os Termos de uso agora (o cadastro). Falso na conta
    /// criada pela administração: quem aceitou não foi ela.
    pub terms_accepted: bool,
}

/// Login com senha pelo email (canônico).
pub async fn password_login_by_email(
    db: &PgPool,
    email: &str,
) -> Result<Option<PasswordLogin>, sqlx::Error> {
    sqlx::query_as!(
        PasswordLogin,
        r#"select p.user_id, u.email as "email!", p.password_hash
           from users u
           join password_credentials p on p.user_id = u.id
           where u.email = $1"#,
        email
    )
    .fetch_optional(db)
    .await
}

pub async fn password_login_of_user(
    db: &PgPool,
    user_id: i64,
) -> Result<Option<PasswordLogin>, sqlx::Error> {
    sqlx::query_as!(
        PasswordLogin,
        r#"select p.user_id, u.email as "email!", p.password_hash
           from password_credentials p
           join users u on u.id = p.user_id
           where p.user_id = $1"#,
        user_id
    )
    .fetch_optional(db)
    .await
}

/// Cria o usuário, com o nome exibido, o email e o login com senha. O aceite
/// dos Termos de uso, com `terms_accepted`, é de agora: o cadastro só é
/// guardado com ele marcado, e a conta nasce no máximo 1 hora depois. Email
/// que outra conta pegou desde o pedido → 409 `auth.email_taken`. Devolve o id
/// do usuário. Na transação de quem chama.
pub async fn create_password_user(
    conn: &mut PgConnection,
    user: NewPasswordUser<'_>,
) -> Result<i64, ApiError> {
    let user_id = sqlx::query_scalar!(
        "insert into users (display_name, email, locale, terms_accepted_at)
         values ($1, $2, $3, case when $4 then now() end)
         on conflict (email) do nothing
         returning id",
        user.display_name,
        user.email,
        user.locale.as_str(),
        user.terms_accepted
    )
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(ApiError::conflict("auth.email_taken"))?;
    insert_password(conn, user_id, user.password_hash).await?;
    Ok(user_id)
}

/// Dá senha a uma conta que ainda não tem, na transação de quem chama. Sem
/// email → 409 `auth.email_required`: é o login com ela.
pub async fn add_password(
    conn: &mut PgConnection,
    user_id: i64,
    password_hash: &str,
) -> Result<(), ApiError> {
    lock_user(conn, user_id).await?;
    if password_login_exists(conn, user_id).await? {
        return Err(ApiError::conflict("auth.password_exists"));
    }
    if !has_email(conn, user_id).await? {
        return Err(ApiError::conflict("auth.email_required"));
    }
    insert_password(conn, user_id, password_hash).await?;
    Ok(())
}

/// Troca o hash da senha. Sem senha → 409 `auth.no_password`.
pub async fn update_password(
    conn: &mut PgConnection,
    user_id: i64,
    password_hash: &str,
) -> Result<(), ApiError> {
    let done = sqlx::query!(
        "update password_credentials set password_hash = $2 where user_id = $1",
        user_id,
        password_hash
    )
    .execute(conn)
    .await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::conflict("auth.no_password"));
    }
    Ok(())
}

/// A senha da conta passa a ser esta, tenha ela senha ou não (quem entrou pelo
/// email). A conta sem email é recusada pelo banco, e quem chama já sabe que
/// ela tem. `true` se ela já tinha senha (trocou; senão, criou).
pub async fn set_password(
    conn: &mut PgConnection,
    user_id: i64,
    password_hash: &str,
) -> Result<bool, sqlx::Error> {
    // `xmax` é zero na linha inserida e o id da transação na atualizada.
    sqlx::query_scalar!(
        r#"insert into password_credentials (user_id, password_hash) values ($1, $2)
           on conflict (user_id) do update set password_hash = excluded.password_hash
           returning xmax <> 0 as "replaced!""#,
        user_id,
        password_hash
    )
    .fetch_one(conn)
    .await
}

/// Tira a senha. Sem senha → 409 `auth.no_password`.
pub async fn remove_password(conn: &mut PgConnection, user_id: i64) -> Result<(), ApiError> {
    let done = sqlx::query!(
        "delete from password_credentials where user_id = $1",
        user_id
    )
    .execute(conn)
    .await?;
    if done.rows_affected() == 0 {
        return Err(ApiError::conflict("auth.no_password"));
    }
    Ok(())
}

async fn insert_password(
    conn: &mut PgConnection,
    user_id: i64,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "insert into password_credentials (user_id, password_hash) values ($1, $2)",
        user_id,
        password_hash
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn password_login_exists(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select exists (select 1 from password_credentials where user_id = $1) as "exists!""#,
        user_id
    )
    .fetch_one(conn)
    .await
}
