//! SQL do elenco dos times em andamento: quantos jogadores ativos cada um
//! tem, a marca de desfalque avisado (`shorthanded_since`), o que a
//! organização manteve (`shorthanded_kept`), quem ficou sem série a jogar
//! (`bracket_done_at`, que `matches` grava), e a entrada e a saída de
//! reservas depois do início.

use sqlx::PgConnection;

use crate::{tenants::TenantId, tournaments::TournamentId};

/// Um time do torneio, com o elenco de agora.
pub struct LineupRow {
    pub id: i64,
    pub name: Option<String>,
    /// Apelido do capitão (vazio: conta excluída).
    pub captain: String,
    /// Na chave, sem desistência, com o torneio em andamento.
    pub in_play: bool,
    /// Sem série a jogar (`teams.bracket_done_at`): não espera a organização.
    pub done: bool,
    /// Jogadores no time que continuam na comunidade.
    pub active: i64,
    /// A organização já foi avisada do desfalque de agora.
    pub marked: bool,
    pub kept: Option<i16>,
}

/// Todos os times do torneio, com os ativos de cada um.
pub async fn lineups(
    conn: &mut PgConnection,
    tournament: TournamentId,
) -> Result<Vec<LineupRow>, sqlx::Error> {
    sqlx::query_as!(
        LineupRow,
        r#"select t.id, t.name, coalesce(c.nickname, '') as "captain!",
                  (r.status = 'in_progress' and t.seed is not null
                   and t.withdrawn_at is null) as "in_play!",
                  t.bracket_done_at is not null as "done!",
                  (select count(*) from participants p
                   join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
                   where p.tournament_id = t.tournament_id and p.team_id = t.id
                     and m.left_at is null) as "active!",
                  t.shorthanded_since is not null as "marked!",
                  t.shorthanded_kept as kept
           from teams t
           join tournaments r on r.id = t.tournament_id
           left join tenant_members c on c.tenant_id = t.tenant_id and c.user_id = t.captain
           where t.tournament_id = $1
           order by t.id"#,
        tournament.get()
    )
    .fetch_all(conn)
    .await
}

/// Grava a marca e o mantido de cada time em `ids` (as listas andam juntas):
/// `pending` marca o desfalque avisado (desde agora, ou desde quando já
/// estava) ou a tira; `kept` é o número de ativos mantido.
pub async fn save_lineup_marks(
    conn: &mut PgConnection,
    tournament: TournamentId,
    ids: &[i64],
    pending: &[bool],
    kept: &[Option<i16>],
) -> Result<(), sqlx::Error> {
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query!(
        r#"update teams t
           set shorthanded_since = case when x.pending
                                        then coalesce(t.shorthanded_since, now()) end,
               shorthanded_kept = x.kept
           from unnest($2::bigint[], $3::bool[], $4::smallint[]) as x(id, pending, kept)
           where t.tournament_id = $1 and t.id = x.id"#,
        tournament.get(),
        ids,
        pending,
        kept as &[Option<i16>]
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Inscreve `user_id`, membro ativo, como reserva do torneio em andamento:
/// sem time nem check-in (`added_by`: a organização que adicionou). `false`
/// se ele não é membro ativo.
pub async fn insert_reserve(
    conn: &mut PgConnection,
    tenant: TenantId,
    tournament: TournamentId,
    user_id: i64,
    added_by: Option<i64>,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query!(
        r#"insert into participants (tenant_id, tournament_id, user_id, added_by)
           select $1::bigint, $2::bigint, $3::bigint, $4::bigint
           from tenant_members
           where tenant_id = $1 and user_id = $3 and left_at is null"#,
        tenant.get(),
        tournament.get(),
        user_id,
        added_by
    )
    .execute(conn)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Quem saiu do torneio volta a reserva (limpa `dropped_at`).
pub async fn undrop(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"update participants set dropped_at = null, dropped_by = null
           where tournament_id = $1 and user_id = $2"#,
        tournament.get(),
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Os torneios TDM em andamento do tenant em que `user_id` está inscrito (num
/// time ou de reserva): os que mudam de elenco quando ele sai ou volta à
/// comunidade.
pub async fn playing_in(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: i64,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select t.slug from participants p
           join tournaments t on t.id = p.tournament_id
           where p.tenant_id = $1 and p.user_id = $2
             and t.status = 'in_progress' and t.mode = 'tdm'
           order by t.id"#,
        tenant.get(),
        user_id
    )
    .fetch_all(conn)
    .await
}

/// Grava quais times de `ids` ficaram sem série a jogar (`done`, na mesma
/// ordem): marca desde agora (quem já estava fica com a de antes) ou tira.
pub async fn save_bracket_done(
    conn: &mut PgConnection,
    tournament: TournamentId,
    ids: &[i64],
    done: &[bool],
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"update teams t
           set bracket_done_at = case when x.done then coalesce(t.bracket_done_at, now()) end
           from unnest($2::bigint[], $3::bool[]) as x(id, done)
           where t.tournament_id = $1 and t.id = x.id"#,
        tournament.get(),
        ids,
        done
    )
    .execute(conn)
    .await?;
    Ok(())
}
