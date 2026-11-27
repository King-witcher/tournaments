//! A rotina das imagens: a última passada, os uploads abandonados, as
//! contagens das horas passadas e a fila do que sai do bucket.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

/// Quando a rotina diária passou pela última vez.
pub async fn last_sweep(db: &PgPool) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!("select swept_at from feedback_sweeps")
        .fetch_optional(db)
        .await
}

pub async fn mark_swept(db: &PgPool, at: DateTime<Utc>) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"insert into feedback_sweeps (swept_at) values ($1)
           on conflict (singleton) do update set swept_at = excluded.swept_at"#,
        at
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Apaga os uploads pedidos antes de `before` e nunca usados.
pub async fn delete_pending_before(db: &PgPool, before: DateTime<Utc>) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!(
        "delete from feedback_images where feedback_id is null and created_at < $1",
        before
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Apaga as contagens de upload das horas que começaram antes de `before`.
pub async fn delete_counts_before(db: &PgPool, before: DateTime<Utc>) -> Result<(), sqlx::Error> {
    sqlx::query!("delete from feedback_upload_counts where hour < $1", before)
        .execute(db)
        .await?;
    Ok(())
}

/// Até `limit` objetos da fila cuja URL de upload venceu antes de `now`, os
/// mais antigos primeiro.
pub async fn queued(
    db: &PgPool,
    limit: usize,
    now: DateTime<Utc>,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select object_key from feedback_image_deletions
           where upload_expires_at < $2
           order by queued_at, object_key limit $1"#,
        i64::try_from(limit).unwrap_or(i64::MAX),
        now
    )
    .fetch_all(db)
    .await
}

/// Tira da fila os objetos já apagados do bucket.
pub async fn dequeue(db: &PgPool, keys: &[String]) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "delete from feedback_image_deletions where object_key = any($1)",
        keys
    )
    .execute(db)
    .await?;
    Ok(())
}
