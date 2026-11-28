//! O usuário da conta logada.

use sqlx::{PgConnection, PgPool};

use crate::auth::{CurrentUser, UserRow};

/// Usuário de id `id`; `None` se a conta não existe mais ou foi excluída (a
/// sessão dela, no Redis, fica sem efeito até expirar).
pub async fn find_user(db: &PgPool, id: i64) -> Result<Option<CurrentUser>, sqlx::Error> {
    let row = sqlx::query_as!(
        UserRow,
        r#"select id, display_name, avatar_key, avatar_url, locale, is_superadmin
           from users where id = $1 and deleted_at is null"#,
        id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(CurrentUser::from_row))
}

pub async fn user_by_id(db: &PgPool, id: i64) -> Result<CurrentUser, sqlx::Error> {
    let row = sqlx::query_as!(
        UserRow,
        r#"select id, display_name, avatar_key, avatar_url, locale, is_superadmin
           from users where id = $1"#,
        id
    )
    .fetch_one(db)
    .await?;
    Ok(CurrentUser::from_row(row))
}

/// Uma conta para a personificação: `None` se ela não existe;
/// `Some((excluída, superadmin))`.
pub async fn impersonation_target(
    db: &PgPool,
    id: i64,
) -> Result<Option<(bool, bool)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"select deleted_at is not null as "deleted!", is_superadmin from users where id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| (r.deleted, r.is_superadmin)))
}

pub async fn set_display_name(
    conn: &mut PgConnection,
    id: i64,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!("update users set display_name = $1 where id = $2", name, id)
        .execute(conn)
        .await?;
    Ok(())
}
