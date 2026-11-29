//! Todo o SQL do domínio: participação, criação, posse e listas aqui; a
//! exclusão do tenant em `deletion.rs`.

mod deletion;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::{PgConnection, PgPool, types::Json};

use super::{MyTenant, PersonLabel, Role, TenantId};
use crate::{
    audit,
    auth::{CurrentUser, UserRow, resolve_avatar},
    shared::{ApiError, public_url, token},
};

pub use deletion::*;

/// Participação ativa de um usuário num tenant, lida pelo extractor
/// `TenantMember`: quem saiu é tratado como quem é de fora.
pub struct Membership {
    pub tenant: TenantId,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub role: Role,
    pub nickname: String,
    pub deletion_scheduled_for: Option<DateTime<Utc>>,
    pub logo_key: Option<String>,
    pub cover_key: Option<String>,
}

pub async fn membership(
    db: &PgPool,
    slug: &str,
    user_id: i64,
) -> Result<Option<Membership>, ApiError> {
    let row = sqlx::query!(
        r#"select t.id, t.slug, t.name, t.description, m.role, m.nickname, t.deletion_due_at, t.logo_key, t.cover_key
           from tenants t
           join tenant_members m on m.tenant_id = t.id
           where t.slug = $1 and m.user_id = $2 and m.left_at is null"#,
        slug,
        user_id
    )
    .fetch_optional(db)
    .await?;

    row.map(|r| {
        Ok(Membership {
            tenant: TenantId::new(r.id),
            slug: r.slug,
            name: r.name,
            description: r.description,
            role: Role::from_db(&r.role)?,
            nickname: r.nickname,
            deletion_scheduled_for: r.deletion_due_at,
            logo_key: r.logo_key,
            cover_key: r.cover_key,
        })
    })
    .transpose()
}

/// O usuário `user_id` (conta não excluída) e a participação ativa dele no
/// tenant `slug`, numa query só (o extractor `TenantMember`). `None` sem a
/// conta; `Some((user, None))` sem a participação.
pub async fn user_and_membership(
    db: &PgPool,
    slug: &str,
    user_id: i64,
) -> Result<Option<(CurrentUser, Option<Membership>)>, ApiError> {
    let Some(r) = sqlx::query!(
        r#"select u.id, u.display_name, u.avatar_key, u.avatar_url, u.locale, u.is_superadmin,
                  t.id as "tenant_id?", t.slug as "slug?", t.name as "name?", t.description,
                  m.role as "role?", m.nickname as "nickname?", t.deletion_due_at, t.logo_key, t.cover_key
           from users u
           left join tenant_members m
                  on m.user_id = u.id and m.left_at is null
                 and m.tenant_id = (select id from tenants where slug = $2)
           left join tenants t on t.id = m.tenant_id
           where u.id = $1 and u.deleted_at is null"#,
        user_id,
        slug
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    let user = CurrentUser::from_row(UserRow {
        id: r.id,
        display_name: r.display_name,
        avatar_key: r.avatar_key,
        avatar_url: r.avatar_url,
        locale: r.locale,
        is_superadmin: r.is_superadmin,
    });
    let membership = match (r.tenant_id, r.slug, r.name, r.role, r.nickname) {
        (Some(id), Some(slug), Some(name), Some(role), Some(nickname)) => Some(Membership {
            tenant: TenantId::new(id),
            slug,
            name,
            description: r.description,
            role: Role::from_db(&role)?,
            nickname,
            deletion_scheduled_for: r.deletion_due_at,
            logo_key: r.logo_key,
            cover_key: r.cover_key,
        }),
        _ => None,
    };
    Ok(Some((user, membership)))
}

/// A linha de um usuário num tenant, ativa ou de quem saiu.
pub struct Standing {
    /// Membro agora; falso para quem saiu ou foi removido.
    pub active: bool,
    pub nickname: String,
}

/// Se `user_id` é (ou já foi) membro do tenant: para a prévia do convite.
pub async fn standing(
    db: &PgPool,
    tenant: TenantId,
    user_id: i64,
) -> Result<Option<Standing>, sqlx::Error> {
    sqlx::query_as!(
        Standing,
        r#"select left_at is null as "active!", nickname
           from tenant_members where tenant_id = $1 and user_id = $2"#,
        tenant.get(),
        user_id
    )
    .fetch_optional(db)
    .await
}

/// Uma participação, como vem do JSON de `user_and_memberships`.
#[derive(Deserialize, Debug)]
struct MembershipRow {
    id: i64,
    slug: String,
    name: String,
    description: Option<String>,
    role: String,
    nickname: String,
    deletion_due_at: Option<DateTime<Utc>>,
    logo_key: Option<String>,
    cover_key: Option<String>,
}

/// O usuário `user_id` (conta não excluída) e as participações ativas dele,
/// na ordem em que entrou, numa query só (as participações agregadas em
/// JSON): o extractor `Memberships`. `None` sem a conta.
pub async fn user_and_memberships(
    db: &PgPool,
    user_id: i64,
) -> Result<Option<(CurrentUser, Vec<Membership>)>, ApiError> {
    let Some(r) = sqlx::query!(
        r#"select u.id, u.display_name, u.avatar_key, u.avatar_url, u.locale, u.is_superadmin,
                  (select json_agg(x order by x.joined_at, x.id) from (
                       select t.id, t.slug, t.name, t.description, m.role, m.nickname,
                              t.deletion_due_at, t.logo_key, t.cover_key, m.joined_at
                       from tenant_members m
                       join tenants t on t.id = m.tenant_id
                       where m.user_id = u.id and m.left_at is null) x)
                      as "memberships: Json<Vec<MembershipRow>>"
           from users u
           where u.id = $1 and u.deleted_at is null"#,
        user_id
    )
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };
    let user = CurrentUser::from_row(UserRow {
        id: r.id,
        display_name: r.display_name,
        avatar_key: r.avatar_key,
        avatar_url: r.avatar_url,
        locale: r.locale,
        is_superadmin: r.is_superadmin,
    });
    let memberships = r
        .memberships
        .map(|j| j.0)
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            Ok(Membership {
                tenant: TenantId::new(m.id),
                slug: m.slug,
                name: m.name,
                description: m.description,
                role: Role::from_db(&m.role)?,
                nickname: m.nickname,
                deletion_scheduled_for: m.deletion_due_at,
                logo_key: m.logo_key,
                cover_key: m.cover_key,
            })
        })
        .collect::<Result<_, ApiError>>()?;
    Ok(Some((user, memberships)))
}

/// Cria o tenant com `owner_id` como owner, desde que ele ainda não seja
/// owner de `max_owned` tenants.
pub async fn create_with_owner(
    db: &PgPool,
    owner_id: i64,
    slug: &str,
    name: &str,
    nickname: &str,
    max_owned: i64,
) -> Result<(), ApiError> {
    let mut tx = db.begin().await?;
    // Trava a linha do usuário: duas criações simultâneas não furam o limite.
    sqlx::query_scalar!("select id from users where id = $1 for update", owner_id)
        .fetch_one(&mut *tx)
        .await?;
    let owned = sqlx::query_scalar!(
        r#"select count(*) as "count!" from tenant_members where user_id = $1 and role = 'owner'"#,
        owner_id
    )
    .fetch_one(&mut *tx)
    .await?;
    if owned >= max_owned {
        return Err(ApiError::conflict("tenant.limit_reached"));
    }

    let invite_code = free_invite_code(&mut tx).await?;
    let tenant_id = sqlx::query_scalar!(
        r#"insert into tenants (slug, name, invite_token) values ($1, $2, $3)
           on conflict (slug) do nothing returning id"#,
        slug,
        name,
        invite_code
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(ApiError::conflict("tenant.slug_taken"))?;
    sqlx::query!(
        "insert into tenant_members (tenant_id, user_id, role, nickname) values ($1, $2, 'owner', $3)",
        tenant_id,
        owner_id,
        nickname
    )
    .execute(&mut *tx)
    .await?;
    let entry = audit::Entry::by(audit::Action::TenantCreated, owner_id)
        .tenant(tenant_id, name)
        .target(audit::Target::new(
            audit::TargetType::Tenant,
            Some(tenant_id),
            name,
        ));
    audit::record(&mut tx, entry).await?;
    tx.commit().await?;
    Ok(())
}

/// Um código de convite que nenhuma comunidade e nenhum torneio usa: a prévia
/// procura nas duas tabelas, e um código repetido entre elas levaria a pessoa ao
/// lugar errado. Gravações simultâneas ficam com o gatilho
/// `*_invite_token_taken` e o `unique` de cada coluna.
pub async fn free_invite_code(conn: &mut PgConnection) -> Result<String, sqlx::Error> {
    loop {
        let code = token::random_invite_code();
        let taken = sqlx::query_scalar!(
            r#"select exists (select 1 from tenants where invite_token = $1)
                   or exists (select 1 from tournaments where invite_token = $1) as "taken!""#,
            code
        )
        .fetch_one(&mut *conn)
        .await?;
        if !taken {
            return Ok(code);
        }
    }
}

/// Grava o nome e a descrição do tenant.
pub async fn update_details(
    conn: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    description: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update tenants set name = $2, description = $3 where id = $1",
        tenant.get(),
        name,
        description
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Troca o slug do tenant; o antigo fica livre. O banco reescreve na mesma
/// transação o caminho guardado nas notificações, na fila do Discord e nos
/// avisos do outbox (trigger `tenants_slug_moved`). 409 `tenant.slug_taken`.
pub async fn rename(conn: &mut PgConnection, tenant: TenantId, slug: &str) -> Result<(), ApiError> {
    let done = sqlx::query!(
        "update tenants set slug = $2 where id = $1",
        tenant.get(),
        slug
    )
    .execute(conn)
    .await;
    match done {
        Ok(_) => Ok(()),
        Err(sqlx::Error::Database(e)) if e.constraint() == Some("tenants_slug_key") => {
            Err(ApiError::conflict("tenant.slug_taken"))
        }
        Err(e) => Err(e.into()),
    }
}

/// Passa a posse do tenant de `from` para `to`, membro ativo que ainda não é
/// owner de `max_owned` tenants: `from` vira organizer. Erros: 404
/// `member.not_found`, 409 `member.deletion_scheduled` (`to` pediu a
/// exclusão da conta), 409 `member.owner_limit_reached` `{max}` e 403
/// `tenant.forbidden` se `from` deixou de ser o owner no meio do caminho.
pub async fn transfer_ownership(
    conn: &mut PgConnection,
    tenant: TenantId,
    from: i64,
    to: i64,
    max_owned: i64,
) -> Result<(), ApiError> {
    // Trava o novo owner, como na criação: o limite dele e a exclusão da
    // conta (que não agenda quem é owner) valem até o commit.
    let deleting = sqlx::query_scalar!(
        r#"select deletion_due_at is not null as "deleting!" from users where id = $1 for update"#,
        to
    )
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(ApiError::not_found("member.not_found"))?;
    sqlx::query_scalar!(
        r#"select user_id from tenant_members
           where tenant_id = $1 and user_id = $2 and left_at is null
           for no key update"#,
        tenant.get(),
        to
    )
    .fetch_optional(&mut *conn)
    .await?
    .ok_or(ApiError::not_found("member.not_found"))?;
    if deleting {
        return Err(ApiError::conflict("member.deletion_scheduled"));
    }
    let owned = sqlx::query_scalar!(
        r#"select count(*) as "count!" from tenant_members where user_id = $1 and role = 'owner'"#,
        to
    )
    .fetch_one(&mut *conn)
    .await?;
    if owned >= max_owned {
        return Err(
            ApiError::conflict("member.owner_limit_reached").with_params([("max", max_owned)])
        );
    }

    // Rebaixa antes de promover: "no máximo um owner" vale na hora (índice
    // único); "pelo menos um", no commit.
    let demoted = sqlx::query!(
        r#"update tenant_members set role = 'organizer'
           where tenant_id = $1 and user_id = $2 and role = 'owner'"#,
        tenant.get(),
        from
    )
    .execute(&mut *conn)
    .await?;
    if demoted.rows_affected() == 0 {
        return Err(ApiError::forbidden("tenant.forbidden"));
    }
    sqlx::query!(
        "update tenant_members set role = 'owner' where tenant_id = $1 and user_id = $2",
        tenant.get(),
        to
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Tenants de que o usuário participa (sem os que deixou), na ordem em que
/// entrou.
pub async fn list_for_user(db: &PgPool, user_id: i64) -> Result<Vec<MyTenant>, ApiError> {
    let rows = sqlx::query!(
        r#"select t.slug, t.name, t.description, m.role, m.nickname, t.deletion_due_at, t.logo_key, t.cover_key
           from tenant_members m
           join tenants t on t.id = m.tenant_id
           where m.user_id = $1 and m.left_at is null
           order by m.joined_at, t.id"#,
        user_id
    )
    .fetch_all(db)
    .await?;

    rows.into_iter()
        .map(|r| {
            Ok(MyTenant {
                slug: r.slug,
                name: r.name,
                description: r.description,
                role: Role::from_db(&r.role)?,
                nickname: r.nickname,
                deletion_scheduled_for: r.deletion_due_at,
                logo_url: r.logo_key.as_deref().and_then(public_url),
                cover_url: r.cover_key.as_deref().and_then(public_url),
            })
        })
        .collect()
}

/// O tenant visto por um usuário que já é membro dele.
pub async fn my_tenant(db: &PgPool, tenant: TenantId, user_id: i64) -> Result<MyTenant, ApiError> {
    let row = sqlx::query!(
        r#"select t.slug, t.name, t.description, m.role, m.nickname, t.deletion_due_at, t.logo_key, t.cover_key
           from tenant_members m
           join tenants t on t.id = m.tenant_id
           where m.tenant_id = $1 and m.user_id = $2"#,
        tenant.get(),
        user_id
    )
    .fetch_one(db)
    .await?;
    Ok(MyTenant {
        slug: row.slug,
        name: row.name,
        description: row.description,
        role: Role::from_db(&row.role)?,
        nickname: row.nickname,
        deletion_scheduled_for: row.deletion_due_at,
        logo_url: row.logo_key.as_deref().and_then(public_url),
        cover_url: row.cover_key.as_deref().and_then(public_url),
    })
}

/// O slug do tenant, que vai nos eventos do tempo real.
pub async fn slug_of(conn: &mut PgConnection, tenant: TenantId) -> Result<String, sqlx::Error> {
    sqlx::query_scalar!("select slug from tenants where id = $1", tenant.get())
        .fetch_one(conn)
        .await
}

/// Organizers e owner ativos do tenant: quem recebe os avisos da organização.
pub async fn staff(conn: &mut PgConnection, tenant: TenantId) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select user_id from tenant_members
           where tenant_id = $1 and role in ('organizer', 'owner') and left_at is null
           order by user_id"#,
        tenant.get()
    )
    .fetch_all(conn)
    .await
}

/// As pessoas `users` no tenant, ativas ou não (quem saiu continua com o
/// apelido; a conta excluída, com o vazio).
pub async fn people(
    conn: &mut PgConnection,
    tenant: TenantId,
    users: &[i64],
) -> Result<Vec<PersonLabel>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select m.user_id, m.nickname, coalesce(u.avatar_key, u.avatar_url) as avatar_url,
                  m.left_at is null as "active!"
           from tenant_members m
           join users u on u.id = m.user_id
           where m.tenant_id = $1 and m.user_id = any($2)"#,
        tenant.get(),
        users
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| PersonLabel {
            user_id: r.user_id,
            nickname: r.nickname,
            avatar_url: resolve_avatar(r.avatar_url),
            active: r.active,
        })
        .collect())
}
