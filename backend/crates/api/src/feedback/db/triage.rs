//! O tratamento na administração: a lista, o detalhe, o estado, a nota,
//! assumir e liberar, excluir.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use super::super::types::{
    FeedbackAuthor, FeedbackContext, FeedbackPerson, FeedbackStatus, FeedbackSummary, Theme,
};
use super::{image_type, person, place};
use crate::{
    auth::resolve_avatar,
    shared::{ApiError, ImageType, Locale},
};

/// Uma página da lista: os feedbacks com o estado em `statuses`, do mais
/// novo, e quantos são ao todo.
pub async fn page(
    db: &PgPool,
    statuses: &[String],
    limit: i64,
    offset: i64,
) -> Result<(Vec<FeedbackSummary>, i64), sqlx::Error> {
    let total = sqlx::query_scalar!(
        r#"select count(*) as "n!" from feedback where status = any($1)"#,
        statuses
    )
    .fetch_one(db)
    .await?;
    let rows = sqlx::query!(
        r#"select f.id as "id!", f.title as "title!", f.status as "status!",
                  f.created_at as "created_at!",
                  f.author_id, a.display_name as "author_name?",
                  coalesce(a.avatar_key, a.avatar_url) as "author_avatar?",
                  f.assignee_id, s.display_name as "assignee_name?",
                  coalesce(s.avatar_key, s.avatar_url) as "assignee_avatar?",
                  (select count(*) from feedback_images i where i.feedback_id = f.id) as "images!"
           from feedback f
           left join users a on a.id = f.author_id
           left join users s on s.id = f.assignee_id
           where f.status = any($1)
           order by f.created_at desc, f.id desc
           limit $2 offset $3"#,
        statuses,
        limit,
        offset
    )
    .fetch_all(db)
    .await?;
    let items = rows
        .into_iter()
        .map(|r| FeedbackSummary {
            id: r.id,
            title: r.title,
            status: FeedbackStatus::from_db(&r.status),
            author: person(r.author_id, r.author_name, r.author_avatar),
            assignee: person(r.assignee_id, r.assignee_name, r.assignee_avatar),
            images: r.images,
            created_at: r.created_at,
        })
        .collect();
    Ok((items, total))
}

/// Um feedback inteiro, sem as imagens.
pub struct Detail {
    pub id: i64,
    pub title: String,
    pub message: Option<String>,
    pub status: FeedbackStatus,
    pub note: Option<String>,
    pub author: Option<FeedbackAuthor>,
    pub assignee: Option<FeedbackPerson>,
    pub context: FeedbackContext,
    pub created_at: DateTime<Utc>,
}

pub async fn detail(db: &PgPool, id: i64) -> Result<Option<Detail>, ApiError> {
    let Some(r) = sqlx::query!(
        r#"select f.id as "id!", f.title as "title!", f.message, f.status as "status!", f.note,
                  f.created_at as "created_at!", f.page_path as "page_path!", f.locale as "locale!",
                  f.user_agent as "user_agent!", f.viewport_width, f.viewport_height, f.theme as "theme!",
                  f.author_id, a.display_name as "author_name?",
                  coalesce(a.avatar_key, a.avatar_url) as "author_avatar?",
                  exists (select 1 from tenant_members m
                          where m.tenant_id = f.tenant_id and m.user_id = f.author_id
                            and m.left_at is null) as "author_member!",
                  f.assignee_id, s.display_name as "assignee_name?",
                  coalesce(s.avatar_key, s.avatar_url) as "assignee_avatar?",
                  t.slug as "tenant_slug?", t.name as "tenant_name?",
                  tr.slug as "tournament_slug?", tr.name as "tournament_name?"
           from feedback f
           left join users a on a.id = f.author_id
           left join users s on s.id = f.assignee_id
           left join tenants t on t.id = f.tenant_id
           left join tournaments tr on tr.id = f.tournament_id
           where f.id = $1"#,
        id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    let author = r.author_id.map(|user_id| FeedbackAuthor {
        user_id,
        display_name: r.author_name.unwrap_or_default(),
        avatar_url: resolve_avatar(r.author_avatar),
        member_of_tenant: r.author_member,
    });
    Ok(Some(Detail {
        id: r.id,
        title: r.title,
        message: r.message,
        status: FeedbackStatus::from_db(&r.status),
        note: r.note,
        author,
        assignee: person(r.assignee_id, r.assignee_name, r.assignee_avatar),
        context: FeedbackContext {
            path: r.page_path,
            locale: Locale::from_db(&r.locale)?,
            user_agent: r.user_agent,
            viewport_width: r.viewport_width,
            viewport_height: r.viewport_height,
            theme: Theme::from_db(&r.theme),
            tenant: place(r.tenant_slug, r.tenant_name),
            tournament: place(r.tournament_slug, r.tournament_name),
        },
        created_at: r.created_at,
    }))
}

/// As imagens anexadas ao feedback, na ordem: id, objeto e tipo.
pub async fn images_of(
    db: &PgPool,
    feedback: i64,
) -> Result<Vec<(i64, String, ImageType)>, ApiError> {
    sqlx::query!(
        r#"select id, object_key, content_type from feedback_images
           where feedback_id = $1 order by position"#,
        feedback
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| Ok((r.id, r.object_key, image_type(&r.content_type)?)))
    .collect()
}

/// Troca o estado. Falso sem o feedback.
pub async fn set_status(db: &PgPool, id: i64, status: FeedbackStatus) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!(
        "update feedback set status = $2 where id = $1",
        id,
        status.as_str()
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Troca a nota (`None` tira). Falso sem o feedback.
pub async fn set_note(db: &PgPool, id: i64, note: Option<&str>) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!("update feedback set note = $2 where id = $1", id, note)
        .execute(db)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Quem assumiu o feedback, com a linha travada até o fim da transação: quem
/// chega junto espera o outro gravar e lê o que ele gravou. `None` sem o
/// feedback, `Some(None)` sem ninguém.
pub async fn lock_assignee(
    conn: &mut PgConnection,
    id: i64,
) -> Result<Option<Option<i64>>, sqlx::Error> {
    sqlx::query_scalar!(
        "select assignee_id from feedback where id = $1 for update",
        id
    )
    .fetch_optional(conn)
    .await
}

/// Atribui o feedback a `user` (a linha travada por `lock_assignee`, sem
/// ninguém).
pub async fn assign(conn: &mut PgConnection, id: i64, user: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update feedback set assignee_id = $2 where id = $1 and assignee_id is null",
        id,
        user
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// O nome exibido de `user` (vazio: conta excluída).
pub async fn display_name(conn: &mut PgConnection, user: i64) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!("select display_name from users where id = $1", user)
        .fetch_one(conn)
        .await
}

/// Marca como visto o feedback `id`, se estava novo. Falso sem o feedback.
pub async fn mark_seen(db: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!(
        r#"update feedback set status = case status when 'new' then 'seen' else status end
           where id = $1"#,
        id
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Tira a atribuição, de quem for (qualquer superadmin libera: quem assumiu
/// pode ter perdido o acesso). Falso sem o feedback.
pub async fn release(db: &PgPool, id: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!("update feedback set assignee_id = null where id = $1", id)
        .execute(db)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// Apaga o feedback (as imagens vão junto, para a fila do bucket). Falso sem
/// ele.
pub async fn delete(conn: &mut PgConnection, id: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!("delete from feedback where id = $1", id)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() == 1)
}
