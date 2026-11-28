//! O envio: a comunidade e o torneio da página, o feedback e as imagens
//! anexadas a ele.

use sqlx::PgConnection;

use super::super::types::Theme;
use crate::shared::Locale;

/// Os ids da comunidade `tenant` e do torneio `tournament` dela, os que
/// existem.
pub async fn resolve_place(
    conn: &mut PgConnection,
    tenant: Option<&str>,
    tournament: Option<&str>,
) -> Result<(Option<i64>, Option<i64>), sqlx::Error> {
    let Some(tenant) = tenant else {
        return Ok((None, None));
    };
    let row = sqlx::query!(
        r#"select t.id, (select id from tournaments where tenant_id = t.id and slug = $2)
                      as "tournament?"
           from tenants t where t.slug = $1"#,
        tenant,
        tournament
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.map_or((None, None), |r| (Some(r.id), r.tournament)))
}

/// O feedback a gravar.
pub struct NewRow<'a> {
    pub author: i64,
    pub title: &'a str,
    pub message: Option<&'a str>,
    pub path: &'a str,
    pub locale: Locale,
    pub user_agent: &'a str,
    pub viewport: (Option<i32>, Option<i32>),
    pub theme: Theme,
    pub tenant: Option<i64>,
    pub tournament: Option<i64>,
}

pub async fn insert(conn: &mut PgConnection, row: &NewRow<'_>) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into feedback
               (author_id, title, message, page_path, locale, user_agent, viewport_width,
                viewport_height, theme, tenant_id, tournament_id)
           values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           returning id"#,
        row.author,
        row.title,
        row.message,
        row.path,
        row.locale.as_str(),
        row.user_agent,
        row.viewport.0,
        row.viewport.1,
        row.theme.as_str(),
        row.tenant,
        row.tournament
    )
    .fetch_one(conn)
    .await
}

/// Anexa ao feedback, na ordem de `ids`, os uploads pendentes de `user`.
/// Quantos foram.
pub async fn attach_images(
    conn: &mut PgConnection,
    feedback: i64,
    user: i64,
    ids: &[i64],
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!(
        r#"update feedback_images f set feedback_id = $1, position = x.n
           from unnest($3::bigint[]) with ordinality as x(id, n)
           where f.id = x.id and f.uploaded_by = $2 and f.feedback_id is null"#,
        feedback,
        user,
        ids
    )
    .execute(conn)
    .await?;
    Ok(done.rows_affected())
}
