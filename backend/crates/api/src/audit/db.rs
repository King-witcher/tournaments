//! A gravação dos eventos (na transação de quem age) e a retenção.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};

use super::{Action, Actor, Entry, Origin};

/// Grava o evento na transação de quem age: a ação e o registro vão juntos
/// ou nenhum vai.
pub async fn record(conn: &mut PgConnection, entry: Entry) -> Result<(), sqlx::Error> {
    record_all(conn, [entry]).await
}

/// Como `record`, com vários eventos numa ida ao banco, na ordem.
pub async fn record_all(
    conn: &mut PgConnection,
    entries: impl IntoIterator<Item = Entry>,
) -> Result<(), sqlx::Error> {
    let rows: Vec<Value> = entries.into_iter().map(row).collect();
    if rows.is_empty() {
        return Ok(());
    }
    insert(conn, rows).await
}

/// Como `record`, mas a ida ao banco acontece também sem evento: o tempo da
/// resposta não diz se havia o que gravar (a falha ao entrar, que só grava
/// na conta que existe).
pub async fn record_if(conn: &mut PgConnection, entry: Option<Entry>) -> Result<(), sqlx::Error> {
    insert(conn, entry.into_iter().map(row).collect()).await
}

/// A conta anonimizada: os eventos sobre ela que guardam o nome dela (os de
/// conta, com o nome exibido de antes, e a troca de apelido, em qualquer
/// comunidade) ficam só com os nomes dos campos que mudaram (`{}`), sem os
/// valores. A troca de papel e os outros eventos de comunidade sobre a pessoa
/// não guardam nome e ficam como estão. O IP e o navegador saem pelo trigger
/// `users_deleted_audit`.
pub async fn forget_account_values(
    conn: &mut PgConnection,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"update audit_events
           set changes = (select jsonb_object_agg(c.key, '{}'::jsonb)
                          from jsonb_each(changes) as c)
           where target_type = 'user' and target_id = $1
             and (starts_with(action, 'account.') or action = $2)
             and changes <> '{}'::jsonb"#,
        user_id,
        Action::MemberNicknameChanged.code()
    )
    .execute(conn)
    .await?;
    Ok(())
}

async fn insert(conn: &mut PgConnection, rows: Vec<Value>) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"insert into audit_events
               (action, origin, actor_id, tenant_id, tenant_label, tournament_id,
                tournament_label, target_type, target_id, target_label, details, changes,
                ip, user_agent)
           select e.action, e.origin, e.actor_id, e.tenant_id, e.tenant_label, e.tournament_id,
                  e.tournament_label, e.target_type, e.target_id, e.target_label,
                  e.details, e.changes, e.ip::inet, e.user_agent
           from jsonb_array_elements($1::jsonb) with ordinality as x(event, n)
           cross join lateral jsonb_to_record(x.event)
                as e(action text, origin text, actor_id bigint, tenant_id bigint,
                     tenant_label text, tournament_id bigint, tournament_label text,
                     target_type text, target_id bigint, target_label text, details jsonb,
                     changes jsonb, ip text, user_agent text)
           order by x.n"#,
        Value::Array(rows)
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// A linha do evento, nos nomes das colunas.
fn row(entry: Entry) -> Value {
    let (origin, actor_id) = match entry.actor {
        Actor::User(id) => (Origin::User, Some(id)),
        Actor::Unknown => (Origin::User, None),
        Actor::System => (Origin::System, None),
    };
    let (tenant_id, tenant_label) = entry.tenant.unzip();
    let (tournament_id, tournament_label) = entry.tournament.unzip();
    let target = entry.target;
    json!({
        "action": entry.action.code(),
        "origin": origin.as_str(),
        "actor_id": actor_id,
        "tenant_id": tenant_id,
        "tenant_label": tenant_label,
        "tournament_id": tournament_id,
        "tournament_label": tournament_label,
        "target_type": target.as_ref().map(|t| t.kind.as_str()),
        "target_id": target.as_ref().and_then(|t| t.id),
        "target_label": target.and_then(|t| t.label),
        "details": Value::Object(entry.details),
        "changes": entry.changes.into_value(),
        "ip": entry.ip.map(|ip| ip.to_string()),
        "user_agent": entry.user_agent,
    })
}

/// O que a retenção fez.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    /// Eventos com mais de um ano que saíram.
    pub deleted: i64,
}

/// A retenção, uma vez por dia: apaga os eventos com mais de um ano. `None`
/// se a última passada foi há menos de um dia. Uma query só (a marca da
/// passada e a exclusão), como custa cada passada do agendador.
pub async fn sweep_due(db: &PgPool, now: DateTime<Utc>) -> Result<Option<Sweep>, sqlx::Error> {
    let row = sqlx::query!(
        r#"with due as (
               insert into audit_sweeps (singleton, swept_at) values (true, $1)
               on conflict (singleton) do update set swept_at = excluded.swept_at
                   where audit_sweeps.swept_at <= $1 - interval '1 day'
               returning 1),
           gone as (
               delete from audit_events
               where created_at < $1 - interval '1 year' and exists (select 1 from due)
               returning 1)
           select exists (select 1 from due) as "due!",
                  (select count(*) from gone) as "deleted!""#,
        now
    )
    .fetch_one(db)
    .await?;
    Ok(row.due.then_some(Sweep {
        deleted: row.deleted,
    }))
}
