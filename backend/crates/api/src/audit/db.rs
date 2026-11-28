//! A gravação dos eventos (na transação de quem age) e a retenção.

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};

use super::{Action, Actor, Entry, Origin, impersonation};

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
/// não guardam nome e ficam como estão. O IP e o navegador ficam: são o
/// rastro (quem a conta era vai para `trace::seal_account`).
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
               (action, origin, actor_id, impersonator_id, tenant_id, tenant_label,
                tournament_id, tournament_label, target_type, target_id, target_label,
                details, changes, ip, user_agent)
           select e.action, e.origin, e.actor_id, e.impersonator_id, e.tenant_id,
                  e.tenant_label, e.tournament_id, e.tournament_label, e.target_type,
                  e.target_id, e.target_label, e.details, e.changes, e.ip::inet, e.user_agent
           from jsonb_array_elements($1::jsonb) with ordinality as x(event, n)
           cross join lateral jsonb_to_record(x.event)
                as e(action text, origin text, actor_id bigint, impersonator_id bigint,
                     tenant_id bigint, tenant_label text, tournament_id bigint,
                     tournament_label text, target_type text, target_id bigint,
                     target_label text, details jsonb, changes jsonb, ip text, user_agent text)
           order by x.n"#,
        Value::Array(rows)
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// A linha do evento, nos nomes das colunas. Com a conta do pedido
/// personificada, o superadmin vai junto de quem agiu (não no que ele mesmo
/// faz, como voltar à própria conta).
fn row(entry: Entry) -> Value {
    let (origin, actor_id) = match entry.actor {
        Actor::User(id) => (Origin::User, Some(id)),
        Actor::Unknown => (Origin::User, None),
        Actor::System => (Origin::System, None),
    };
    let impersonator_id =
        actor_id.and_then(|actor| impersonation::current().filter(|&i| i != actor));
    let (tenant_id, tenant_label) = entry.tenant.unzip();
    let (tournament_id, tournament_label) = entry.tournament.unzip();
    let target = entry.target;
    json!({
        "action": entry.action.code(),
        "origin": origin.as_str(),
        "actor_id": actor_id,
        "impersonator_id": impersonator_id,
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
    /// Registros selados de conta excluída vencidos que saíram.
    pub accounts: i64,
    /// Registros de upload que saíram (um ano depois de o arquivo sair).
    pub uploads: i64,
}

/// A retenção, uma vez por dia: apaga os eventos com mais de um ano, os
/// registros selados de conta excluída vencidos e os de upload de arquivos
/// que saíram há mais de um ano, menos os de quem tem uma retenção legal
/// vigente (`legal_holds`: quem agiu ou a pessoa alvo, no evento). `None` se
/// a última passada foi há menos de um dia. Uma query só (a marca da passada
/// e as exclusões), como custa cada passada do agendador.
pub async fn sweep_due(db: &PgPool, now: DateTime<Utc>) -> Result<Option<Sweep>, sqlx::Error> {
    let row = sqlx::query!(
        r#"with due as (
               insert into audit_sweeps (singleton, swept_at) values (true, $1)
               on conflict (singleton) do update set swept_at = excluded.swept_at
                   where audit_sweeps.swept_at <= $1 - interval '1 day'
               returning 1),
           held as (
               select distinct user_id from legal_holds where held_until > $1),
           gone as (
               delete from audit_events e
               where e.created_at < $1 - interval '1 year' and exists (select 1 from due)
                 and not exists (
                     select 1 from held h
                     where h.user_id = e.actor_id
                        or (e.target_type = 'user' and h.user_id = e.target_id))
               returning 1),
           accounts as (
               delete from deleted_accounts d
               where d.keep_until <= $1 and exists (select 1 from due)
                 and not exists (select 1 from held h where h.user_id = d.user_id)
               returning 1),
           uploads as (
               delete from upload_records r
               where r.released_at < $1 - interval '1 year' and exists (select 1 from due)
                 and not exists (select 1 from held h where h.user_id = r.user_id)
               returning 1)
           select exists (select 1 from due) as "due!",
                  (select count(*) from gone) as "deleted!",
                  (select count(*) from accounts) as "accounts!",
                  (select count(*) from uploads) as "uploads!""#,
        now
    )
    .fetch_one(db)
    .await?;
    Ok(row.due.then_some(Sweep {
        deleted: row.deleted,
        accounts: row.accounts,
        uploads: row.uploads,
    }))
}
