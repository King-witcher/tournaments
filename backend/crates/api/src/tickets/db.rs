//! SQL dos chamados (`tickets`, com o número de cada torneio em
//! `ticket_numbers`), da conversa (`ticket_messages`), das imagens
//! (`ticket_images`, a fila do que sai do bucket em `ticket_image_deletions`,
//! preenchida pelo banco) e das contagens de upload por pessoa.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};

use super::types::TicketStatus;
use crate::{
    shared::{ApiError, ImageType},
    tenants::TenantId,
    tournaments::TournamentId,
};

/// Um chamado lido, com os apelidos de quem aparece nele.
pub struct TicketRow {
    pub id: i64,
    pub number: i32,
    pub title: String,
    pub status: TicketStatus,
    pub author_id: Option<i64>,
    pub author_nickname: Option<String>,
    /// Quem assumiu, só enquanto é da organização ativa.
    pub assignee_id: Option<i64>,
    pub assignee_nickname: Option<String>,
    pub assigned_at: Option<DateTime<Utc>>,
    pub closed_by: Option<i64>,
    pub closed_by_nickname: Option<String>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub match_stage: Option<i16>,
    pub match_key: Option<String>,
    /// A fase da série é eliminação simples.
    pub single: bool,
    pub last_message_at: DateTime<Utc>,
    pub last_message_by_author: bool,
}

/// O chamado travado para mudar.
pub struct Locked {
    pub id: i64,
    pub number: i32,
    pub title: String,
    pub author_id: Option<i64>,
    pub status: TicketStatus,
    /// Quem assumiu, só enquanto é da organização ativa.
    pub assignee_id: Option<i64>,
}

pub struct MessageRow {
    pub id: i64,
    pub author_id: Option<i64>,
    pub nickname: Option<String>,
    pub by_author: bool,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

pub struct ImageRow {
    pub id: i64,
    pub message_id: i64,
    pub object_key: String,
    pub content_type: ImageType,
}

/// Um upload pedido e ainda não enviado com uma mensagem.
pub struct PendingImage {
    pub id: i64,
    pub object_key: String,
    pub content_type: ImageType,
    pub size: i32,
}

fn status(value: &str) -> Result<TicketStatus, ApiError> {
    TicketStatus::from_db(value).ok_or_else(|| {
        tracing::error!(value, "estado de chamado desconhecido no banco");
        ApiError::internal()
    })
}

fn image_type(value: &str) -> Result<ImageType, ApiError> {
    ImageType::from_mime(value).ok_or_else(|| {
        tracing::error!(value, "tipo de imagem de chamado desconhecido no banco");
        ApiError::internal()
    })
}

/// Os chamados do torneio: só o `number` (com ele) e só os de `author`
/// (com ele). Abertos primeiro; em cada grupo, da última mensagem mais
/// recente à mais antiga.
pub async fn rows(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
    number: Option<i32>,
    author: Option<i64>,
) -> Result<Vec<TicketRow>, ApiError> {
    sqlx::query!(
        r#"select k.id, k.number, k.title, k.status, k.author_id, au.nickname as "author_nickname?",
                  a.user_id as "assignee_id?", a.nickname as "assignee_nickname?", k.assigned_at,
                  k.closed_by, cb.nickname as "closed_by_nickname?", k.closed_at, k.created_at,
                  k.match_stage, k.match_key, coalesce(s.bracket = 'single', false) as "single!",
                  lm.created_at as "last_message_at!", lm.by_author as "last_message_by_author!"
           from tickets k
           left join tenant_members au on au.tenant_id = k.tenant_id and au.user_id = k.author_id
           left join tenant_members a on a.tenant_id = k.tenant_id and a.user_id = k.assignee_id
                and a.left_at is null and a.role in ('organizer', 'owner')
           left join tenant_members cb on cb.tenant_id = k.tenant_id and cb.user_id = k.closed_by
           left join tournament_stages s
                on s.tournament_id = k.tournament_id and s.position = k.match_stage
           cross join lateral (select m.created_at, m.by_author from ticket_messages m
                               where m.ticket_id = k.id order by m.id desc limit 1) lm
           where k.tenant_id = $1 and k.tournament_id = $2
             and ($3::int is null or k.number = $3)
             and ($4::bigint is null or k.author_id = $4)
           order by k.status = 'closed', lm.created_at desc, k.id desc"#,
        tenant.get(),
        tournament.get(),
        number,
        author
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|r| {
        Ok(TicketRow {
            id: r.id,
            number: r.number,
            title: r.title,
            status: status(&r.status)?,
            author_id: r.author_id,
            author_nickname: r.author_nickname,
            assigned_at: r.assignee_id.and(r.assigned_at),
            assignee_id: r.assignee_id,
            assignee_nickname: r.assignee_nickname,
            closed_by: r.closed_by,
            closed_by_nickname: r.closed_by_nickname,
            closed_at: r.closed_at,
            created_at: r.created_at,
            match_stage: r.match_stage,
            match_key: r.match_key,
            single: r.single,
            last_message_at: r.last_message_at,
            last_message_by_author: r.last_message_by_author,
        })
    })
    .collect()
}

/// O chamado `number` do torneio, travado até o fim da transação. Quem
/// assumiu é lido depois da trava, numa consulta à parte: lido junto, depois
/// de esperar a trava, viria o da versão de antes de quem a segurava mudar.
pub async fn lock(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
    number: i32,
) -> Result<Option<Locked>, ApiError> {
    let Some(r) = sqlx::query!(
        r#"select id, number, title, author_id, status, assignee_id
           from tickets
           where tenant_id = $1 and tournament_id = $2 and number = $3
           for update"#,
        tenant.get(),
        tournament.get(),
        number
    )
    .fetch_optional(&mut *conn)
    .await?
    else {
        return Ok(None);
    };
    let assignee_id = match r.assignee_id {
        Some(user) => active_staff(conn, tenant, user).await?.then_some(user),
        None => None,
    };
    Ok(Some(Locked {
        id: r.id,
        number: r.number,
        title: r.title,
        author_id: r.author_id,
        status: status(&r.status)?,
        assignee_id,
    }))
}

/// `user` é organizer ou owner ativo da comunidade.
async fn active_staff(
    conn: &mut PgConnection,
    tenant: TenantId,
    user: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select exists(select 1 from tenant_members
                         where tenant_id = $1 and user_id = $2 and left_at is null
                           and role in ('organizer', 'owner')) as "active!""#,
        tenant.get(),
        user
    )
    .fetch_one(conn)
    .await
}

/// `user` ainda é membro ativo da comunidade (quem saiu não recebe aviso).
pub async fn active_member(
    conn: &mut PgConnection,
    tenant: TenantId,
    user: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select exists(select 1 from tenant_members
                         where tenant_id = $1 and user_id = $2 and left_at is null)
                  as "active!""#,
        tenant.get(),
        user
    )
    .fetch_one(conn)
    .await
}

/// Trava a participação de `user` na comunidade até o fim da transação: os
/// pedidos da mesma pessoa contam os limites (abertos, mensagens por hora) um
/// de cada vez. `for no key update`, para não esperar quem só aponta para a
/// linha (as chaves estrangeiras de autoria).
pub async fn lock_person(
    conn: &mut PgConnection,
    tenant: TenantId,
    user: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query_scalar!(
        r#"select 1 as "one!" from tenant_members
           where tenant_id = $1 and user_id = $2
           for no key update"#,
        tenant.get(),
        user
    )
    .fetch_optional(conn)
    .await?;
    Ok(())
}

/// A conversa do chamado, na ordem.
pub async fn messages(
    conn: &mut PgConnection,
    ticket: i64,
) -> Result<Vec<MessageRow>, sqlx::Error> {
    sqlx::query_as!(
        MessageRow,
        r#"select m.id, m.author_id, au.nickname as "nickname?", m.by_author, m.body, m.created_at
           from ticket_messages m
           left join tenant_members au on au.tenant_id = m.tenant_id and au.user_id = m.author_id
           where m.ticket_id = $1
           order by m.id"#,
        ticket
    )
    .fetch_all(conn)
    .await
}

/// As imagens das mensagens do chamado, na ordem em que foram enviadas.
pub async fn images(conn: &mut PgConnection, ticket: i64) -> Result<Vec<ImageRow>, ApiError> {
    sqlx::query!(
        r#"select i.id, i.message_id as "message_id!", i.object_key, i.content_type
           from ticket_images i
           join ticket_messages m on m.id = i.message_id
           where m.ticket_id = $1
           order by i.id"#,
        ticket
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(|r| {
        Ok(ImageRow {
            id: r.id,
            message_id: r.message_id,
            object_key: r.object_key,
            content_type: image_type(&r.content_type)?,
        })
    })
    .collect()
}

/// O próximo número de chamado do torneio. A linha do torneio fica travada até
/// o fim da transação: dois chamados ao mesmo tempo pegam números seguidos.
pub async fn next_number(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into ticket_numbers (tenant_id, tournament_id, last_number) values ($1, $2, 1)
           on conflict (tournament_id)
               do update set last_number = ticket_numbers.last_number + 1
           returning last_number"#,
        tenant.get(),
        tournament.get()
    )
    .fetch_one(conn)
    .await
}

/// Chamados abertos de `user` no torneio.
pub async fn open_by(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select count(*) as "n!" from tickets
           where tournament_id = $1 and author_id = $2 and status = 'open'"#,
        tournament.get(),
        user
    )
    .fetch_one(conn)
    .await
}

/// Mensagens de `user` nos chamados da comunidade desde `since`.
pub async fn messages_since(
    conn: &mut PgConnection,
    tenant: TenantId,
    user: i64,
    since: DateTime<Utc>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select count(*) as "n!" from ticket_messages
           where author_id = $1 and tenant_id = $2 and created_at > $3"#,
        user,
        tenant.get(),
        since
    )
    .fetch_one(conn)
    .await
}

pub struct NewRow<'a> {
    pub tenant: TenantId,
    pub tournament: TournamentId,
    pub number: i32,
    pub title: &'a str,
    pub author: i64,
    /// Posição da fase e a partida no banco.
    pub series: Option<(i16, &'a str)>,
}

pub async fn insert(conn: &mut PgConnection, new: NewRow<'_>) -> Result<i64, sqlx::Error> {
    let (stage, key) = new.series.unzip();
    sqlx::query_scalar!(
        r#"insert into tickets (tenant_id, tournament_id, number, title, author_id, match_stage,
                                match_key)
           values ($1, $2, $3, $4, $5, $6, $7)
           returning id"#,
        new.tenant.get(),
        new.tournament.get(),
        new.number,
        new.title,
        new.author,
        stage,
        key
    )
    .fetch_one(conn)
    .await
}

/// A mensagem de `author` no chamado `ticket`.
pub async fn insert_message(
    conn: &mut PgConnection,
    tenant: TenantId,
    ticket: i64,
    author: i64,
    by_author: bool,
    body: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into ticket_messages (tenant_id, ticket_id, author_id, by_author, body)
           values ($1, $2, $3, $4, $5)
           returning id"#,
        tenant.get(),
        ticket,
        author,
        by_author,
        body
    )
    .fetch_one(conn)
    .await
}

/// `user` assume o chamado `id`, aberto e sem ninguém da organização ativa
/// assumido. Falso se não deu (outra pessoa chegou antes, ou fechou).
pub async fn assign(conn: &mut PgConnection, id: i64, user: i64) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!(
        r#"update tickets k set assignee_id = $2, assigned_at = now()
           where k.id = $1 and k.status = 'open'
             and (k.assignee_id is null
                  or not exists (select 1 from tenant_members a
                                 where a.tenant_id = k.tenant_id and a.user_id = k.assignee_id
                                   and a.left_at is null and a.role in ('organizer', 'owner')))"#,
        id,
        user
    )
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// O apelido de quem assumiu o chamado `id`.
pub async fn assignee_nickname(
    conn: &mut PgConnection,
    id: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select a.nickname from tickets k
           join tenant_members a on a.tenant_id = k.tenant_id and a.user_id = k.assignee_id
           where k.id = $1"#,
        id
    )
    .fetch_optional(conn)
    .await
}

/// Ninguém assumido no chamado `id`.
pub async fn release(conn: &mut PgConnection, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update tickets set assignee_id = null, assigned_at = null where id = $1",
        id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Fecha o chamado `id` por `by`.
pub async fn close(conn: &mut PgConnection, id: i64, by: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update tickets set status = 'closed', closed_by = $2, closed_at = now() where id = $1",
        id,
        by
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Reabre o chamado `id`; `by_author`: foi quem abriu, e o chamado volta a
/// esperar quem assumiu (`author_reopened_at`).
pub async fn reopen(conn: &mut PgConnection, id: i64, by_author: bool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"update tickets set status = 'open', closed_by = null, closed_at = null,
                  author_reopened_at = case when $2 then now() else author_reopened_at end
           where id = $1"#,
        id,
        by_author
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Conta mais um upload pedido por `user` na hora que começa em `hour` e
/// devolve quantos ele pediu nela, este incluído (a linha fica travada até o
/// fim da transação).
pub async fn count_upload(
    conn: &mut PgConnection,
    user: i64,
    hour: DateTime<Utc>,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into ticket_upload_counts (user_id, hour, uploads) values ($1, $2, 1)
           on conflict (user_id, hour) do update set uploads = ticket_upload_counts.uploads + 1
           returning uploads"#,
        user,
        hour
    )
    .fetch_one(conn)
    .await
}

pub struct NewUpload<'a> {
    pub tenant: TenantId,
    pub tournament: TournamentId,
    pub object_key: &'a str,
    pub kind: ImageType,
    pub size: u32,
    pub user: i64,
    pub expires_at: DateTime<Utc>,
}

/// O upload pedido, com a URL valendo até `expires_at`.
pub async fn insert_upload(
    conn: &mut PgConnection,
    new: NewUpload<'_>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar!(
        r#"insert into ticket_images (tenant_id, tournament_id, object_key, content_type, size,
                                      uploaded_by, upload_expires_at)
           values ($1, $2, $3, $4, $5, $6, $7)
           returning id"#,
        new.tenant.get(),
        new.tournament.get(),
        new.object_key,
        new.kind.mime(),
        i32::try_from(new.size).unwrap_or(i32::MAX),
        new.user,
        new.expires_at
    )
    .fetch_one(conn)
    .await
}

/// Os uploads `ids` de `user` no torneio ainda sem mensagem, na ordem de `ids`
/// (os que não são, ficam de fora).
pub async fn pending(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
    user: i64,
    ids: &[i64],
) -> Result<Vec<PendingImage>, ApiError> {
    sqlx::query!(
        r#"select i.id, i.object_key, i.content_type, i.size
           from unnest($4::bigint[]) with ordinality as wanted (id, position)
           join ticket_images i on i.id = wanted.id
           where i.tenant_id = $1 and i.tournament_id = $2 and i.uploaded_by = $3
             and i.message_id is null
           order by wanted.position"#,
        tenant.get(),
        tournament.get(),
        user,
        ids
    )
    .fetch_all(conn)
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

/// Apaga o upload `id` (o banco põe o objeto na fila de exclusão).
pub async fn delete_upload(conn: &mut PgConnection, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!("delete from ticket_images where id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Põe os uploads `ids`, ainda sem mensagem, na mensagem `message`. Quantos
/// foram (menos que `ids`: outro pedido já os usou).
pub async fn attach(
    conn: &mut PgConnection,
    ids: &[i64],
    message: i64,
) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!(
        r#"update ticket_images set message_id = $2, attached_at = now()
           where id = any($1) and message_id is null"#,
        ids,
        message
    )
    .execute(conn)
    .await?;
    Ok(done.rows_affected())
}

/// Quando a rotina diária passou pela última vez.
pub async fn last_sweep(db: &PgPool) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar!("select swept_at from ticket_image_sweeps")
        .fetch_optional(db)
        .await
}

pub async fn mark_swept(db: &PgPool, at: DateTime<Utc>) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"insert into ticket_image_sweeps (swept_at) values ($1)
           on conflict (singleton) do update set swept_at = excluded.swept_at"#,
        at
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Apaga os uploads pedidos antes de `before` e nunca enviados com uma
/// mensagem. Quantos saíram.
pub async fn delete_pending_before(db: &PgPool, before: DateTime<Utc>) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!(
        "delete from ticket_images where message_id is null and created_at < $1",
        before
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Apaga as contagens de upload das horas que começaram antes de `before`.
pub async fn delete_counts_before(db: &PgPool, before: DateTime<Utc>) -> Result<(), sqlx::Error> {
    sqlx::query!("delete from ticket_upload_counts where hour < $1", before)
        .execute(db)
        .await?;
    Ok(())
}

/// Até `limit` objetos da fila de exclusão cuja URL de upload venceu antes de
/// `now`, os mais antigos primeiro.
pub async fn queued(
    db: &PgPool,
    limit: usize,
    now: DateTime<Utc>,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select object_key from ticket_image_deletions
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
        "delete from ticket_image_deletions where object_key = any($1)",
        keys
    )
    .execute(db)
    .await?;
    Ok(())
}
