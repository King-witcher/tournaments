//! As listas da administração, só leitura: comunidades e contas de todo o
//! site, com busca. A busca é por `strpos` em minúsculas: sem `%` e `_` do
//! `like` para escapar.

use sqlx::{PgPool, types::Json};

use super::types::{AdminAccount, AdminPerson, AdminTenant, AdminTenantRef};

/// Uma página das comunidades que `q` acha (todas, sem ela), da mais nova.
pub async fn tenants(
    db: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AdminTenant>, i64), sqlx::Error> {
    let total = sqlx::query_scalar!(
        r#"select count(*) as "n!" from tenants
           where $1::text is null
              or strpos(lower(name), lower($1)) > 0 or strpos(slug, lower($1)) > 0"#,
        q
    )
    .fetch_one(db)
    .await?;
    let rows = sqlx::query!(
        r#"select t.slug, t.name, t.created_at, t.deletion_due_at,
                  o.user_id as "owner_id?", o.display_name as "owner_name?",
                  (select count(*) from tenant_members m
                   where m.tenant_id = t.id and m.left_at is null) as "members!",
                  (select count(*) from tournaments r where r.tenant_id = t.id) as "tournaments!"
           from tenants t
           left join lateral (
               select m.user_id, u.display_name from tenant_members m
               join users u on u.id = m.user_id
               where m.tenant_id = t.id and m.role = 'owner' and m.left_at is null
               order by m.joined_at limit 1) o on true
           where $1::text is null
              or strpos(lower(t.name), lower($1)) > 0 or strpos(t.slug, lower($1)) > 0
           order by t.created_at desc, t.id desc
           limit $2 offset $3"#,
        q,
        limit,
        offset
    )
    .fetch_all(db)
    .await?;
    let items = rows
        .into_iter()
        .map(|r| AdminTenant {
            slug: r.slug,
            name: r.name,
            owner: r.owner_id.map(|user_id| AdminPerson {
                user_id,
                display_name: r.owner_name.unwrap_or_default(),
            }),
            members: r.members,
            tournaments: r.tournaments,
            created_at: r.created_at,
            deletion_due_at: r.deletion_due_at,
        })
        .collect();
    Ok((items, total))
}

/// Uma página das contas que `q` acha (todas, sem ela), da mais nova.
pub async fn accounts(
    db: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AdminAccount>, i64), sqlx::Error> {
    let total = sqlx::query_scalar!(
        r#"select count(*) as "n!" from users
           where $1::text is null or id::text = $1
              or strpos(lower(display_name), lower($1)) > 0
              or strpos(coalesce(email, ''), lower($1)) > 0"#,
        q
    )
    .fetch_one(db)
    .await?;
    let rows = sqlx::query!(
        r#"select u.id, u.display_name, u.deleted_at, u.email, u.is_superadmin, u.created_at,
                  exists (select 1 from user_identities i
                          where i.user_id = u.id and i.provider = 'discord') as "discord!",
                  exists (select 1 from user_identities i
                          where i.user_id = u.id and i.provider = 'google') as "google!",
                  exists (select 1 from password_credentials p where p.user_id = u.id)
                      as "password!",
                  (select json_agg(json_build_object('slug', t.slug, 'name', t.name)
                                   order by m.joined_at, t.id)
                   from tenant_members m join tenants t on t.id = m.tenant_id
                   where m.user_id = u.id and m.left_at is null)
                      as "tenants: Json<Vec<AdminTenantRef>>"
           from users u
           where $1::text is null or u.id::text = $1
              or strpos(lower(u.display_name), lower($1)) > 0
              or strpos(coalesce(u.email, ''), lower($1)) > 0
           order by u.created_at desc, u.id desc
           limit $2 offset $3"#,
        q,
        limit,
        offset
    )
    .fetch_all(db)
    .await?;
    let items = rows
        .into_iter()
        .map(|r| AdminAccount {
            user_id: r.id,
            display_name: r.display_name,
            deleted: r.deleted_at.is_some(),
            discord: r.discord,
            google: r.google,
            password: r.password,
            email: r.email,
            tenants: r.tenants.map(|j| j.0).unwrap_or_default(),
            is_superadmin: r.is_superadmin,
            created_at: r.created_at,
        })
        .collect();
    Ok((items, total))
}
