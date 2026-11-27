//! O que o navegador pede antes do envio: os uploads pendentes de cada pessoa
//! e a contagem deles por hora.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use super::image_type;
use crate::shared::{ApiError, ImageType};

/// Conta mais um upload pedido por `user` na hora que começa em `hour` e
/// devolve quantos ele pediu nela, este incluído (a linha fica travada até o
/// fim da transação, como em `screenshots`).
pub async fn count_upload(
    conn: &mut PgConnection,
    user: i64,
    hour: DateTime<Utc>,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into feedback_upload_counts (user_id, hour, uploads) values ($1, $2, 1)
           on conflict (user_id, hour)
               do update set uploads = feedback_upload_counts.uploads + 1
           returning uploads"#,
        user,
        hour
    )
    .fetch_one(conn)
    .await
}

/// O upload pedido por `user`, pendente até o envio do feedback.
pub async fn insert_upload(
    conn: &mut PgConnection,
    object_key: &str,
    kind: ImageType,
    size: u32,
    user: i64,
    upload_expires_at: DateTime<Utc>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into feedback_images
               (object_key, content_type, size, uploaded_by, upload_expires_at)
           values ($1, $2, $3, $4, $5)
           returning id"#,
        object_key,
        kind.mime(),
        i32::try_from(size).unwrap_or(i32::MAX),
        user,
        upload_expires_at
    )
    .fetch_one(conn)
    .await
}

/// Um upload pendente.
pub struct PendingImage {
    pub id: i64,
    pub object_key: String,
    pub content_type: ImageType,
    pub size: i32,
}

/// Os uploads pendentes de `user` entre `ids` (os de outra pessoa, já usados
/// ou apagados ficam de fora).
pub async fn pending_of(
    db: &PgPool,
    user: i64,
    ids: &[i64],
) -> Result<Vec<PendingImage>, ApiError> {
    sqlx::query!(
        r#"select id, object_key, content_type, size from feedback_images
           where id = any($1) and uploaded_by = $2 and feedback_id is null"#,
        ids,
        user
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| {
        Ok(PendingImage {
            id: r.id,
            object_key: r.object_key,
            content_type: image_type(&r.content_type)?,
            size: r.size,
        })
    })
    .collect()
}

/// Apaga a imagem `id` (o banco põe o objeto na fila de exclusão).
pub async fn delete_image(db: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!("delete from feedback_images where id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}
