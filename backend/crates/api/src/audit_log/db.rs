//! As três leituras do registro, cada uma com o escopo fixo na query (a da
//! conta pelo alvo, a da comunidade pelo `tenant_id`, a do superadmin pela
//! data), para o índice dele valer também no plano genérico; os filtros são
//! opcionais. O nome das pessoas é lido na hora: na comunidade, o apelido
//! dela (o de quem saiu continua; o da conta excluída é vazio, o marcador),
//! também das pessoas e dos times citados pelo id (`people`, `teams`).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;

use super::{
    cursor::Cursor,
    types::{AuditEvent, AuditPerson, AuditScope, AuditTarget, AuditTeam},
};
use crate::{
    audit::{Action, Origin, TargetType},
    shared::ApiError,
    tenants::TenantId,
    tournaments::TournamentId,
};

/// Os filtros que as três leituras dividem.
pub struct Filters {
    /// Quem agiu ou o alvo.
    pub person: Option<i64>,
    /// Um código ou um domínio.
    pub action: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub cursor: Option<Cursor>,
}

impl Filters {
    fn cursor_at(&self) -> Option<DateTime<Utc>> {
        self.cursor.map(|c| c.at)
    }

    fn cursor_id(&self) -> Option<i64> {
        self.cursor.map(|c| c.id)
    }
}

/// O escopo da leitura do superadmin.
pub struct AdminScope<'a> {
    pub tenant_slug: Option<&'a str>,
    pub tenant_id: Option<i64>,
    pub tournament_id: Option<i64>,
}

/// Uma linha lida, igual nas três queries.
struct Row {
    id: i64,
    action: String,
    origin: String,
    created_at: DateTime<Utc>,
    actor_id: Option<i64>,
    actor_name: Option<String>,
    impersonator_id: Option<i64>,
    impersonator_name: Option<String>,
    tenant_id: Option<i64>,
    tenant_label: Option<String>,
    tenant_slug: Option<String>,
    tournament_id: Option<i64>,
    tournament_label: Option<String>,
    tournament_slug: Option<String>,
    target_type: Option<String>,
    target_id: Option<i64>,
    target_label: Option<String>,
    target_name: Option<String>,
    details: Value,
    changes: Value,
    ip: Option<String>,
    user_agent: Option<String>,
}

/// A atividade da conta `user_id`: os `account.*` de que ela é o alvo.
pub async fn account(
    db: &PgPool,
    user_id: i64,
    filters: &Filters,
    limit: i64,
) -> Result<Vec<AuditEvent>, ApiError> {
    let rows = sqlx::query_as!(
        Row,
        r#"select e.id, e.action, e.origin, e.created_at,
                  e.actor_id, au.display_name as "actor_name?",
                  e.impersonator_id, null::text as "impersonator_name?",
                  e.tenant_id, e.tenant_label, null::text as "tenant_slug?",
                  e.tournament_id, e.tournament_label, null::text as "tournament_slug?",
                  e.target_type, e.target_id, e.target_label,
                  tu.display_name as "target_name?",
                  e.details, e.changes, host(e.ip) as "ip?", e.user_agent
           from audit_events e
           left join users au on au.id = e.actor_id
           left join users tu on tu.id = e.target_id
           where e.target_type = 'user' and e.target_id = $1
             and starts_with(e.action, 'account.')
             and ($2::text is null or e.action = $2 or split_part(e.action, '.', 1) = $2)
             and ($3::timestamptz is null or e.created_at >= $3)
             and ($4::timestamptz is null or e.created_at < $4)
             and ($5::timestamptz is null or (e.created_at, e.id) < ($5, $6))
           order by e.created_at desc, e.id desc
           limit $7"#,
        user_id,
        filters.action,
        filters.from,
        filters.to,
        filters.cursor_at(),
        filters.cursor_id(),
        limit
    )
    .fetch_all(db)
    .await?;
    rows.into_iter().map(|r| event(r, false)).collect()
}

/// O registro da comunidade (os eventos com o escopo dela; os de conta nunca
/// têm), com os nomes pelo apelido nela; `tournament` é o slug de um torneio
/// dela.
pub async fn tenant(
    db: &PgPool,
    tenant: TenantId,
    tournament: Option<&str>,
    filters: &Filters,
    limit: i64,
) -> Result<Vec<AuditEvent>, ApiError> {
    let rows = sqlx::query_as!(
        Row,
        r#"select e.id, e.action, e.origin, e.created_at,
                  e.actor_id, coalesce(am.nickname, au.display_name) as "actor_name?",
                  e.impersonator_id, null::text as "impersonator_name?",
                  e.tenant_id, e.tenant_label, t.slug as "tenant_slug?",
                  e.tournament_id, e.tournament_label, r.slug as "tournament_slug?",
                  e.target_type, e.target_id, e.target_label,
                  coalesce(tm.nickname, tu.display_name) as "target_name?",
                  e.details, e.changes, null::text as "ip?", null::text as "user_agent?"
           from audit_events e
           left join users au on au.id = e.actor_id
           left join tenant_members am on am.tenant_id = e.tenant_id and am.user_id = e.actor_id
           left join users tu on e.target_type = 'user' and tu.id = e.target_id
           left join tenant_members tm
                  on e.target_type = 'user' and tm.tenant_id = e.tenant_id
                 and tm.user_id = e.target_id
           left join tenants t on t.id = e.tenant_id
           left join tournaments r on r.id = e.tournament_id and r.tenant_id = e.tenant_id
           where e.tenant_id = $1
             and ($2::bigint is null or e.actor_id = $2
                  or (e.target_type = 'user' and e.target_id = $2))
             and ($3::text is null or e.action = $3 or split_part(e.action, '.', 1) = $3)
             and ($4::text is null or e.tournament_id =
                  (select x.id from tournaments x where x.tenant_id = $1 and x.slug = $4))
             and ($5::timestamptz is null or e.created_at >= $5)
             and ($6::timestamptz is null or e.created_at < $6)
             and ($7::timestamptz is null or (e.created_at, e.id) < ($7, $8))
           order by e.created_at desc, e.id desc
           limit $9"#,
        tenant.get(),
        filters.person,
        filters.action,
        tournament,
        filters.from,
        filters.to,
        filters.cursor_at(),
        filters.cursor_id(),
        limit
    )
    .fetch_all(db)
    .await?;
    rows.into_iter().map(|r| event(r, false)).collect()
}

/// O registro de um torneio da comunidade: os eventos com o escopo dela e
/// dele (as duas colunas, para um id de torneio errado nunca trazer evento de
/// outra comunidade), com os nomes pelo apelido nela. `tournament` saiu de
/// `tournaments::find` com o mesmo `tenant`.
pub async fn tournament(
    db: &PgPool,
    tenant: TenantId,
    tournament: TournamentId,
    filters: &Filters,
    limit: i64,
) -> Result<Vec<AuditEvent>, ApiError> {
    let rows = sqlx::query_as!(
        Row,
        r#"select e.id, e.action, e.origin, e.created_at,
                  e.actor_id, coalesce(am.nickname, au.display_name) as "actor_name?",
                  e.impersonator_id, null::text as "impersonator_name?",
                  e.tenant_id, e.tenant_label, t.slug as "tenant_slug?",
                  e.tournament_id, e.tournament_label, r.slug as "tournament_slug?",
                  e.target_type, e.target_id, e.target_label,
                  coalesce(tm.nickname, tu.display_name) as "target_name?",
                  e.details, e.changes, null::text as "ip?", null::text as "user_agent?"
           from audit_events e
           left join users au on au.id = e.actor_id
           left join tenant_members am on am.tenant_id = e.tenant_id and am.user_id = e.actor_id
           left join users tu on e.target_type = 'user' and tu.id = e.target_id
           left join tenant_members tm
                  on e.target_type = 'user' and tm.tenant_id = e.tenant_id
                 and tm.user_id = e.target_id
           left join tenants t on t.id = e.tenant_id
           left join tournaments r on r.id = e.tournament_id and r.tenant_id = e.tenant_id
           where e.tenant_id = $1 and e.tournament_id = $2
             and ($3::bigint is null or e.actor_id = $3
                  or (e.target_type = 'user' and e.target_id = $3))
             and ($4::text is null or e.action = $4 or split_part(e.action, '.', 1) = $4)
             and ($5::timestamptz is null or e.created_at >= $5)
             and ($6::timestamptz is null or e.created_at < $6)
             and ($7::timestamptz is null or (e.created_at, e.id) < ($7, $8))
           order by e.created_at desc, e.id desc
           limit $9"#,
        tenant.get(),
        tournament.get(),
        filters.person,
        filters.action,
        filters.from,
        filters.to,
        filters.cursor_at(),
        filters.cursor_id(),
        limit
    )
    .fetch_all(db)
    .await?;
    rows.into_iter().map(|r| event(r, false)).collect()
}

/// Todo o registro, com os ids da comunidade e do torneio (os filtros do
/// superadmin, também dos que já saíram) e os nomes exibidos.
pub async fn admin(
    db: &PgPool,
    scope: AdminScope<'_>,
    filters: &Filters,
    limit: i64,
) -> Result<Vec<AuditEvent>, ApiError> {
    let rows = sqlx::query_as!(
        Row,
        r#"select e.id, e.action, e.origin, e.created_at,
                  e.actor_id, au.display_name as "actor_name?",
                  e.impersonator_id, iu.display_name as "impersonator_name?",
                  e.tenant_id, e.tenant_label, t.slug as "tenant_slug?",
                  e.tournament_id, e.tournament_label, r.slug as "tournament_slug?",
                  e.target_type, e.target_id, e.target_label,
                  tu.display_name as "target_name?",
                  e.details, e.changes, host(e.ip) as "ip?", e.user_agent
           from audit_events e
           left join users au on au.id = e.actor_id
           left join users iu on iu.id = e.impersonator_id
           left join users tu on e.target_type = 'user' and tu.id = e.target_id
           left join tenants t on t.id = e.tenant_id
           left join tournaments r on r.id = e.tournament_id and r.tenant_id = e.tenant_id
           where ($1::text is null or e.tenant_id = (select x.id from tenants x where x.slug = $1))
             and ($2::bigint is null or e.tenant_id = $2)
             and ($3::bigint is null or e.tournament_id = $3)
             and ($4::bigint is null or e.actor_id = $4 or e.impersonator_id = $4
                  or (e.target_type = 'user' and e.target_id = $4))
             and ($5::text is null or e.action = $5 or split_part(e.action, '.', 1) = $5)
             and ($6::timestamptz is null or e.created_at >= $6)
             and ($7::timestamptz is null or e.created_at < $7)
             and ($8::timestamptz is null or (e.created_at, e.id) < ($8, $9))
           order by e.created_at desc, e.id desc
           limit $10"#,
        scope.tenant_slug,
        scope.tenant_id,
        scope.tournament_id,
        filters.person,
        filters.action,
        filters.from,
        filters.to,
        filters.cursor_at(),
        filters.cursor_id(),
        limit
    )
    .fetch_all(db)
    .await?;
    rows.into_iter().map(|r| event(r, true)).collect()
}

/// A linha como a API a devolve; `ids`: com os ids internos do escopo (só
/// na administração).
fn event(r: Row, ids: bool) -> Result<AuditEvent, ApiError> {
    let unknown = |what: &str, value: &str| {
        tracing::error!(what, value, "valor desconhecido no registro de auditoria");
        ApiError::internal()
    };
    let action = Action::from_code(&r.action).ok_or_else(|| unknown("action", &r.action))?;
    let target = match r.target_type {
        Some(kind) => Some(AuditTarget {
            kind: TargetType::from_db(&kind).ok_or_else(|| unknown("target_type", &kind))?,
            id: r.target_id,
            label: r.target_label,
            name: r.target_name,
        }),
        None => None,
    };
    let scope = |id: Option<i64>, slug, label: Option<String>| {
        Some(AuditScope {
            id: id.filter(|_| ids),
            slug,
            label: label?,
        })
    };
    Ok(AuditEvent {
        id: r.id,
        action,
        origin: Origin::from_db(&r.origin),
        created_at: r.created_at,
        actor: r.actor_id.map(|user_id| AuditPerson {
            user_id,
            name: r.actor_name.unwrap_or_default(),
        }),
        impersonated: r.impersonator_id.is_some(),
        impersonator: r
            .impersonator_id
            .filter(|_| ids)
            .map(|user_id| AuditPerson {
                user_id,
                name: r.impersonator_name.unwrap_or_default(),
            }),
        tenant: scope(r.tenant_id, r.tenant_slug, r.tenant_label),
        tournament: scope(r.tournament_id, r.tournament_slug, r.tournament_label),
        target,
        details: r.details,
        changes: r.changes,
        ip: r.ip,
        user_agent: r.user_agent,
    })
}

/// O nome de agora de cada pessoa de `ids` (`cited`): na comunidade
/// (`tenant`), o apelido nela, senão o nome exibido; vazio para a conta
/// excluída (e para um id que não existe mais).
pub async fn people(
    db: &PgPool,
    tenant: Option<TenantId>,
    ids: &[i64],
) -> Result<BTreeMap<i64, String>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query!(
        r#"select x.id as "id!", coalesce(m.nickname, u.display_name) as "name?"
           from unnest($2::bigint[]) as x(id)
           left join users u on u.id = x.id
           left join tenant_members m on m.tenant_id = $1::bigint and m.user_id = x.id"#,
        tenant.map(|t| t.get()),
        ids
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.id, r.name.unwrap_or_default()))
        .collect())
}

/// Os times de `ids` (`cited`) como estão agora, com o nome do capitão como
/// em `people`; na comunidade (`tenant`), só os dela. O time apagado fica de
/// fora.
pub async fn teams(
    db: &PgPool,
    tenant: Option<TenantId>,
    ids: &[i64],
) -> Result<BTreeMap<i64, AuditTeam>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows = sqlx::query!(
        r#"select t.id, t.name, coalesce(m.nickname, u.display_name) as "captain?",
                  r.mode = 'duel' as "solo!"
           from teams t
           join tournaments r on r.id = t.tournament_id
           left join users u on u.id = t.captain
           left join tenant_members m on m.tenant_id = $1::bigint and m.user_id = t.captain
           where t.id = any($2::bigint[]) and ($1::bigint is null or t.tenant_id = $1)"#,
        tenant.map(|t| t.get()),
        ids
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let team = AuditTeam {
                name: r.name,
                captain: r.captain.unwrap_or_default(),
                solo: r.solo,
            };
            (r.id, team)
        })
        .collect())
}
