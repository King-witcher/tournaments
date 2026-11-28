use sqlx::PgConnection;

use super::types::Participant;
use crate::{auth::resolve_avatars, tenants::TenantId, tournaments::TournamentId};

/// Inscritos do torneio (ou só `only_user`), na ordem de inscrição, com o
/// seed e a desistência do time de cada um.
pub async fn list(
    conn: &mut PgConnection,
    tournament: TournamentId,
    only_user: Option<i64>,
) -> Result<Vec<Participant>, sqlx::Error> {
    let mut rows = sqlx::query_as!(
        Participant,
        r#"select p.user_id, m.nickname, coalesce(u.avatar_key, u.avatar_url) as avatar_url,
                  p.registered_at,
                  p.checked_in_at is not null as "checked_in!", p.team_id,
                  t.seed as "seed?",
                  t.withdrawn_at is not null as "withdrawn!",
                  m.left_at is not null as "left!",
                  p.dropped_at is not null as "dropped!"
           from participants p
           join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
           join users u on u.id = p.user_id
           left join teams t on t.tournament_id = p.tournament_id and t.id = p.team_id
           where p.tournament_id = $1 and ($2::bigint is null or p.user_id = $2)
           order by p.registered_at, p.user_id"#,
        tournament.get(),
        only_user
    )
    .fetch_all(conn)
    .await?;
    resolve_avatars(&mut rows, |p| &mut p.avatar_url);
    Ok(rows)
}

pub async fn is_registered(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select exists(select 1 from participants where tournament_id = $1 and user_id = $2)
           as "registered!""#,
        tournament.get(),
        user_id
    )
    .fetch_one(conn)
    .await
}

/// Uma inscrição de um membro, num torneio do tenant.
pub struct Registration {
    /// Slug do torneio.
    pub tournament: String,
    pub checked_in: bool,
}

/// As inscrições de `user_id` nos torneios do tenant, em qualquer status.
pub async fn registrations_of(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: i64,
) -> Result<Vec<Registration>, sqlx::Error> {
    sqlx::query_as!(
        Registration,
        r#"select t.slug as tournament, p.checked_in_at is not null as "checked_in!"
           from participants p
           join tournaments t on t.tenant_id = p.tenant_id and t.id = p.tournament_id
           where p.tenant_id = $1 and p.user_id = $2"#,
        tenant.get(),
        user_id
    )
    .fetch_all(conn)
    .await
}

/// Inscreve `user_id` se ele for membro ativo do tenant; `false` se não é.
/// No duelo, o banco cria o time dele junto. `added_by` é o organizador que
/// inscreveu. Com `checked_in`, o check-in já entra feito (pelo organizador,
/// se foi ele quem inscreveu). Quem chama já conferiu que ele não está
/// inscrito, com o torneio travado.
pub async fn insert(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
    user_id: i64,
    added_by: Option<i64>,
    checked_in: bool,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        r#"insert into participants (tenant_id, tournament_id, user_id, added_by,
                                     checked_in_at, checked_in_by)
           select $1::bigint, $2::bigint, $3::bigint, $4::bigint,
                  case when $5 then now() end, case when $5 then $4::bigint end
           from tenant_members
           where tenant_id = $1 and user_id = $3 and left_at is null"#,
        tenant.get(),
        tournament.get(),
        user_id,
        added_by,
        checked_in
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// `false` se `user_id` não estava inscrito. No duelo, o time dele sai junto
/// (o time sai com a inscrição do capitão).
pub async fn delete(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "delete from participants where tournament_id = $1 and user_id = $2",
        tournament.get(),
        user_id
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Tira as inscrições de quem saiu do tenant, saiu do torneio ou está num
/// time que desistiu, ao desfazer o início (com o torneio já fora de
/// andamento: inscrito de torneio iniciado não sai). No duelo, o time sai
/// junto.
pub async fn delete_departed(
    conn: &mut PgConnection,
    tournament: TournamentId,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        r#"delete from participants p
           using tenant_members m
           where m.tenant_id = p.tenant_id and m.user_id = p.user_id and p.tournament_id = $1
             and (m.left_at is not null or p.dropped_at is not null
                  or exists(select 1 from teams t
                            where t.tournament_id = p.tournament_id and t.id = p.team_id
                              and t.withdrawn_at is not null))"#,
        tournament.get()
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}

/// Marca o check-in de `user_id` (`by`: o organizador que marcou; `None`, o
/// próprio). Quem já tinha feito continua com o horário e o autor de antes.
/// `None` se ele não está inscrito; senão, se o check-in foi feito agora.
pub async fn check_in(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
    by: Option<i64>,
) -> Result<Option<bool>, sqlx::Error> {
    // O `from` lê a linha como estava antes do `update`.
    sqlx::query_scalar!(
        r#"update participants p
           set checked_in_by = case when p.checked_in_at is null then $3 else p.checked_in_by end,
               checked_in_at = coalesce(p.checked_in_at, now())
           from participants old
           where p.tournament_id = $1 and p.user_id = $2
             and old.tournament_id = p.tournament_id and old.user_id = p.user_id
           returning old.checked_in_at is null as "changed!""#,
        tournament.get(),
        user_id,
        by
    )
    .fetch_optional(conn)
    .await
}

/// Desfaz o check-in de `user_id`. `None` se ele não está inscrito; senão, se
/// havia check-in.
pub async fn undo_check_in(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
) -> Result<Option<bool>, sqlx::Error> {
    // O `from` lê a linha como estava antes do `update`.
    sqlx::query_scalar!(
        r#"update participants p set checked_in_at = null, checked_in_by = null
           from participants old
           where p.tournament_id = $1 and p.user_id = $2
             and old.tournament_id = p.tournament_id and old.user_id = p.user_id
           returning old.checked_in_at is not null as "changed!""#,
        tournament.get(),
        user_id
    )
    .fetch_optional(conn)
    .await
}
