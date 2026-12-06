mod formation;
mod lineup;
mod stages;

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, types::Json};

pub use formation::*;
pub use lineup::*;
pub use stages::*;

use super::{
    seed_order::Entrant,
    team::{StageTeam, StoredMember, StoredTeam},
};
use crate::{
    auth::{resolve_avatar, resolve_avatars},
    tenants::TenantId,
    tournaments::TournamentId,
};

/// Uma linha de time com um jogador (sem jogador: o time desistido que ficou
/// sem ninguém); `group` junta as do mesmo time.
struct Row {
    id: i64,
    name: Option<String>,
    seed: Option<i32>,
    rating_at_start: Option<i32>,
    captain: i64,
    withdrawn_at: Option<DateTime<Utc>>,
    /// As linhas do time em `stage_teams`, na ordem das fases.
    stages: Option<Json<Vec<StageTeam>>>,
    /// `None` no time sem jogadores.
    user_id: Option<i64>,
    nickname: Option<String>,
    avatar_url: Option<String>,
    left: Option<bool>,
    /// O apelido do capitão (`group` o guarda só quando ele não é do time).
    captain_nickname: Option<String>,
    /// `teams.bracket_done_at` gravado.
    bracket_done: bool,
    /// O torneio é um duelo.
    solo: bool,
}

/// Junta as linhas consecutivas de cada time, na ordem em que vieram. O
/// apelido do capitão fica em `former_captain` só no time de que ele não é
/// (o desistido guarda o capitão de quando desistiu).
fn group(rows: impl IntoIterator<Item = Row>) -> Vec<StoredTeam> {
    let mut teams: Vec<StoredTeam> = Vec::new();
    for r in rows {
        let member = r.user_id.map(|user_id| StoredMember {
            user_id,
            nickname: r.nickname.unwrap_or_default(),
            avatar_url: resolve_avatar(r.avatar_url),
            left: r.left.unwrap_or_default(),
        });
        match teams.last_mut() {
            Some(team) if team.id == r.id => team.members.extend(member),
            _ => teams.push(StoredTeam {
                id: r.id,
                name: r.name,
                solo: r.solo,
                seed: r.seed,
                rating_at_start: r.rating_at_start,
                captain: r.captain,
                former_captain: r.captain_nickname,
                withdrawn: r.withdrawn_at.is_some(),
                withdrawn_at: r.withdrawn_at,
                members: member.into_iter().collect(),
                stages: r.stages.map(|s| s.0).unwrap_or_default(),
                bracket_done: r.bracket_done,
            }),
        }
    }
    for team in &mut teams {
        if team.has(team.captain) {
            team.former_captain = None;
        }
    }
    teams
}

/// Os times do torneio com os jogadores (o capitão primeiro, depois na ordem
/// de inscrição): pelo seed e, sem seed, na ordem de criação (no duelo, a de
/// inscrição). `seeded_only`: só os que têm seed, os da chave depois de
/// iniciar.
pub async fn list(
    conn: &mut PgConnection,
    tournament: TournamentId,
    seeded_only: bool,
) -> Result<Vec<StoredTeam>, sqlx::Error> {
    let mut all = list_in(conn, &[tournament], seeded_only).await?;
    Ok(all.pop().unwrap_or_default())
}

/// Como `list`, de vários torneios numa query só: os times de cada um, na
/// ordem de `tournaments`.
async fn list_in(
    conn: &mut PgConnection,
    tournaments: &[TournamentId],
    seeded_only: bool,
) -> Result<Vec<Vec<StoredTeam>>, sqlx::Error> {
    let ids: Vec<i64> = tournaments.iter().map(|t| t.get()).collect();
    let rows = sqlx::query!(
        r#"select t.tournament_id, t.id, t.name, t.seed, t.rating_at_start, t.captain,
                  t.withdrawn_at, t.bracket_done_at is not null as "bracket_done!",
                  (select r.mode = 'duel' from tournaments r where r.id = t.tournament_id) as "solo!",
                  (select json_agg(json_build_object('stage', s.stage,
                                                     'checked_in_at', s.checked_in_at,
                                                     'seed', s.seed) order by s.stage)
                   from stage_teams s
                   where s.tournament_id = t.tournament_id and s.team_id = t.id)
                      as "stages: Json<Vec<StageTeam>>",
                  p.user_id as "user_id?", m.nickname as "nickname?",
                  coalesce(u.avatar_key, u.avatar_url) as avatar_url,
                  m.left_at is not null as "left?", c.nickname as "captain_nickname?"
           from teams t
           left join participants p on p.tournament_id = t.tournament_id and p.team_id = t.id
           left join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
           left join users u on u.id = p.user_id
           left join tenant_members c on c.tenant_id = t.tenant_id and c.user_id = t.captain
           where t.tournament_id = any($1) and (not $2 or t.seed is not null)
           order by t.tournament_id, t.seed nulls last, t.created_at, t.id,
                    p.user_id <> t.captain, p.registered_at, p.user_id"#,
        &ids,
        seeded_only
    )
    .fetch_all(conn)
    .await?;
    let mut by_tournament: HashMap<i64, Vec<Row>> = HashMap::new();
    for r in rows {
        by_tournament.entry(r.tournament_id).or_default().push(Row {
            id: r.id,
            name: r.name,
            seed: r.seed,
            rating_at_start: r.rating_at_start,
            captain: r.captain,
            withdrawn_at: r.withdrawn_at,
            stages: r.stages,
            user_id: r.user_id,
            nickname: r.nickname,
            avatar_url: r.avatar_url,
            left: r.left,
            captain_nickname: r.captain_nickname,
            bracket_done: r.bracket_done,
            solo: r.solo,
        });
    }
    Ok(ids
        .iter()
        .map(|id| group(by_tournament.remove(id).unwrap_or_default()))
        .collect())
}

/// O time `team` do torneio, com os jogadores; `None` se não é dele.
pub async fn find(
    conn: &mut PgConnection,
    tournament: TournamentId,
    team: i64,
) -> Result<Option<StoredTeam>, sqlx::Error> {
    Ok(list(conn, tournament, false)
        .await?
        .into_iter()
        .find(|t| t.id == team))
}

/// Quem jogou algum mapa pelo time `team` e não está mais nele (substituído,
/// tirado do time ou levado a outro), pelo apelido.
pub async fn former_players(
    conn: &mut PgConnection,
    tournament: TournamentId,
    team: i64,
) -> Result<Vec<StoredMember>, sqlx::Error> {
    let mut rows = sqlx::query_as!(
        StoredMember,
        r#"select p.user_id, m.nickname, coalesce(u.avatar_key, u.avatar_url) as avatar_url,
                  m.left_at is not null as "left!"
           from participants p
           join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
           join users u on u.id = p.user_id
           where p.tournament_id = $1 and p.team_id is distinct from $2
             and exists (select 1
                         from match_game_players x
                         join match_games g on g.tournament_id = x.tournament_id
                                           and g.id = x.game_id
                         where x.tournament_id = p.tournament_id and x.user_id = p.user_id
                           and case x.side when 'a' then g.side_a else g.side_b end = $2)
           order by m.nickname collate "C", p.user_id"#,
        tournament.get(),
        team
    )
    .fetch_all(conn)
    .await?;
    resolve_avatars(&mut rows, |m| &mut m.avatar_url);
    Ok(rows)
}

/// Os times da chave: os que têm seed, pelo seed, com os jogadores. Depois
/// de iniciar, os seeds são 1..N entre os elegíveis (`finalize_seeding`).
pub async fn seeded(
    conn: &mut PgConnection,
    tournament: TournamentId,
) -> Result<Vec<StoredTeam>, sqlx::Error> {
    list(conn, tournament, true).await
}

/// Como `seeded`, de vários torneios numa query só, na ordem de
/// `tournaments`.
pub async fn seeded_in(
    conn: &mut PgConnection,
    tournaments: &[TournamentId],
) -> Result<Vec<Vec<StoredTeam>>, sqlx::Error> {
    list_in(conn, tournaments, true).await
}

/// Os times `ids` de qualquer torneio do tenant, com os jogadores, pelo id.
pub async fn by_ids(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &[i64],
) -> Result<Vec<StoredTeam>, sqlx::Error> {
    let rows = sqlx::query_as!(
        Row,
        r#"select t.id, t.name, t.seed, t.rating_at_start, t.captain, t.withdrawn_at,
                  t.bracket_done_at is not null as "bracket_done!",
                  (select r.mode = 'duel' from tournaments r where r.id = t.tournament_id) as "solo!",
                  null::json as "stages: Json<Vec<StageTeam>>",
                  p.user_id as "user_id?", m.nickname as "nickname?",
                  coalesce(u.avatar_key, u.avatar_url) as avatar_url,
                  m.left_at is not null as "left?", c.nickname as "captain_nickname?"
           from teams t
           left join participants p on p.tournament_id = t.tournament_id and p.team_id = t.id
           left join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
           left join users u on u.id = p.user_id
           left join tenant_members c on c.tenant_id = t.tenant_id and c.user_id = t.captain
           where t.tenant_id = $1 and t.id = any($2)
           order by t.id, p.user_id <> t.captain, p.registered_at, p.user_id"#,
        tenant.get(),
        ids
    )
    .fetch_all(conn)
    .await?;
    Ok(group(rows))
}

/// Os times para o seeding, na ordem de criação (no duelo, a de inscrição),
/// com o check-in de todos os jogadores e quantos são.
pub async fn entrants(
    conn: &mut PgConnection,
    tournament: TournamentId,
) -> Result<Vec<Entrant>, sqlx::Error> {
    sqlx::query_as!(
        Entrant,
        r#"select t.id, t.seed, bool_and(p.checked_in_at is not null) as "checked_in!",
                  count(*) as "players!"
           from teams t
           join participants p on p.tournament_id = t.tournament_id and p.team_id = t.id
           where t.tournament_id = $1
           group by t.id
           order by t.created_at, t.id"#,
        tournament.get()
    )
    .fetch_all(conn)
    .await
}

/// Grava o seeding: `order` (ids de times) recebe 1..N, na ordem, e os
/// outros times ficam sem seed.
pub async fn save_seeds(
    conn: &mut PgConnection,
    tournament: TournamentId,
    order: &[i64],
) -> Result<(), sqlx::Error> {
    // Limpa antes, para a troca de posições não esbarrar no unique.
    sqlx::query!(
        "update teams set seed = null where tournament_id = $1 and seed is not null",
        tournament.get()
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        r#"update teams t set seed = o.seed::integer
           from unnest($2::bigint[]) with ordinality as o(id, seed)
           where t.tournament_id = $1 and t.id = o.id"#,
        tournament.get(),
        order
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Grava o rating do início de cada time de `ratings` (id do time e rating em
/// centésimos), para o menor rating. Só antes de o torneio entrar em
/// andamento: o banco congela a coluna depois.
pub async fn save_start_ratings(
    conn: &mut PgConnection,
    tournament: TournamentId,
    ratings: &[(i64, i32)],
) -> Result<(), sqlx::Error> {
    let (ids, values): (Vec<i64>, Vec<i32>) = ratings.iter().copied().unzip();
    sqlx::query!(
        r#"update teams t set rating_at_start = r.rating
           from unnest($2::bigint[], $3::integer[]) as r(id, rating)
           where t.tournament_id = $1 and t.id = r.id"#,
        tournament.get(),
        &ids,
        &values
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Apaga o rating do início e a marca de quem ficou sem série a jogar
/// (desfazer o início), depois de o torneio sair de andamento.
pub async fn clear_start_marks(
    conn: &mut PgConnection,
    tournament: TournamentId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update teams set rating_at_start = null, bracket_done_at = null
         where tournament_id = $1
           and (rating_at_start is not null or bracket_done_at is not null)",
        tournament.get()
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Guarda a seed do sorteio no torneio (o u64 bit a bit no bigint).
pub async fn save_draw_seed(
    conn: &mut PgConnection,
    tournament: TournamentId,
    seed: u64,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "update tournaments set seeding_seed = $2 where id = $1",
        tournament.get(),
        seed as i64
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// O time da desistência marcada por `withdraw`.
pub struct Withdrawal {
    /// Na chave (com seed); fora dela, nada muda.
    pub in_bracket: bool,
    /// Desistiu agora (já tinha desistido: `false`).
    pub withdrew: bool,
    /// O nome do time (`None` no duelo e nos sem nome).
    pub name: Option<String>,
    pub captain: i64,
}

/// Marca a desistência do time `team` no torneio em andamento (`by`: o
/// organizador que marcou). O time que já tinha desistido fica como estava.
/// `None` se o time não é do torneio.
pub async fn withdraw(
    conn: &mut PgConnection,
    tournament: TournamentId,
    team: i64,
    by: Option<i64>,
) -> Result<Option<Withdrawal>, sqlx::Error> {
    let Some(row) = sqlx::query!(
        r#"select seed is not null as "in_bracket!", withdrawn_at is null as "active!", name,
                  captain
           from teams where tournament_id = $1 and id = $2"#,
        tournament.get(),
        team
    )
    .fetch_optional(&mut *conn)
    .await?
    else {
        return Ok(None);
    };
    let withdrew = row.in_bracket && row.active;
    if withdrew {
        sqlx::query!(
            r#"update teams set withdrawn_at = now(), withdrawn_by = $3
               where tournament_id = $1 and id = $2 and withdrawn_at is null"#,
            tournament.get(),
            team,
            by
        )
        .execute(conn)
        .await?;
    }
    Ok(Some(Withdrawal {
        in_bracket: row.in_bracket,
        withdrew,
        name: row.name,
        captain: row.captain,
    }))
}

/// `user_id` está saindo da comunidade (`by`: quem removeu; `None`, saiu
/// sozinho): o time dele desiste se está na chave e nenhum outro jogador dele
/// continua na comunidade (no duelo, sempre); se ele era o capitão e alguém
/// fica, a capitania passa adiante. Devolve, se o time dele está na chave,
/// quem ficou com a capitania (`None` dentro: ela não mudou).
pub async fn withdraw_departing(
    conn: &mut PgConnection,
    tournament: TournamentId,
    user_id: i64,
    by: Option<i64>,
) -> Result<Option<Option<i64>>, sqlx::Error> {
    let team = sqlx::query!(
        r#"select t.id, t.seed is not null as "seeded!",
                  not exists(select 1 from participants o
                             join tenant_members m
                               on m.tenant_id = o.tenant_id and m.user_id = o.user_id
                             where o.tournament_id = t.tournament_id and o.team_id = t.id
                               and o.user_id <> $2 and m.left_at is null) as "last!"
           from participants p
           join teams t on t.tournament_id = p.tournament_id and t.id = p.team_id
           where p.tournament_id = $1 and p.user_id = $2"#,
        tournament.get(),
        user_id
    )
    .fetch_optional(&mut *conn)
    .await?;
    let Some(team) = team.filter(|t| t.seeded) else {
        return Ok(None);
    };
    // Nos times, o capitão que sai passa a capitania ao jogador do time
    // inscrito há mais tempo que continua na comunidade.
    let captain = hand_over(conn, tournament, team.id, user_id, true).await?;
    if team.last {
        withdraw(conn, tournament, team.id, by).await?;
    }
    Ok(Some(captain))
}

/// O time de um usuário num torneio (`of_user_in`).
pub struct UserTeam {
    /// O time dele, com os jogadores; `None` sem inscrição ou sem time.
    pub team: Option<StoredTeam>,
    /// O torneio já tem algum time (no TDM antes do início: quem está fora
    /// de todos fica de reserva).
    pub any_formed: bool,
    /// Ele saiu do torneio em andamento (`participants.dropped_at`): sem
    /// time e sem ser reserva.
    pub dropped: bool,
}

/// O time de `user_id` em cada torneio de `tournaments`, se o torneio já
/// tem algum time e se ele saiu do torneio, numa query só (a lista dos torneios de quem vê e o perfil
/// do membro), na ordem de `tournaments`. Os ids entram por `(select $1)`
/// para o Postgres reusar o plano genérico (`stage_rows` em `matches` diz
/// por quê).
pub async fn of_user_in(
    conn: &mut PgConnection,
    tournaments: &[TournamentId],
    user_id: i64,
) -> Result<Vec<UserTeam>, sqlx::Error> {
    let ids: Vec<i64> = tournaments.iter().map(|t| t.get()).collect();
    let rows = sqlx::query!(
        r#"select q.id as "tournament_id!",
                  exists(select 1 from teams x where x.tournament_id = q.id) as "formed!",
                  coalesce(me.dropped_at is not null, false) as "dropped!",
                  t.id as "id?", t.name as "name?", t.seed as "seed?", t.rating_at_start, t.captain as "captain?",
                  t.withdrawn_at as "withdrawn_at?", coalesce(t.bracket_done_at is not null, false) as "bracket_done!",
                  (select r.mode = 'duel' from tournaments r where r.id = q.id) as "solo!",
                  p.user_id as "user_id?", m.nickname as "nickname?", coalesce(u.avatar_key, u.avatar_url) as "avatar_url?",
                  m.left_at is not null as "left?", c.nickname as "captain_nickname?"
           from unnest((select $1::bigint[])) as q(id)
           left join participants me on me.tournament_id = q.id and me.user_id = $2
           left join teams t on t.tournament_id = q.id and t.id = me.team_id
           left join participants p on p.tournament_id = t.tournament_id and p.team_id = t.id
           left join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
           left join users u on u.id = p.user_id
           left join tenant_members c on c.tenant_id = t.tenant_id and c.user_id = t.captain
           order by q.id, p.user_id <> t.captain, p.registered_at, p.user_id"#,
        &ids,
        user_id
    )
    .fetch_all(conn)
    .await?;
    // Por torneio: se tem algum time e se ele saiu.
    let mut state: HashMap<i64, (bool, bool)> = HashMap::new();
    let mut members: HashMap<i64, Vec<Row>> = HashMap::new();
    for r in rows {
        state.insert(r.tournament_id, (r.formed, r.dropped));
        let (Some(id), Some(captain), Some(user_id), Some(nickname)) =
            (r.id, r.captain, r.user_id, r.nickname)
        else {
            continue;
        };
        members.entry(r.tournament_id).or_default().push(Row {
            id,
            name: r.name,
            seed: r.seed,
            rating_at_start: r.rating_at_start,
            captain,
            withdrawn_at: r.withdrawn_at,
            stages: None,
            user_id: Some(user_id),
            nickname: Some(nickname),
            avatar_url: r.avatar_url,
            left: r.left,
            captain_nickname: r.captain_nickname,
            bracket_done: r.bracket_done,
            solo: r.solo,
        });
    }
    Ok(ids
        .iter()
        .map(|id| {
            let (any_formed, dropped) = state.get(id).copied().unwrap_or_default();
            UserTeam {
                team: group(members.remove(id).unwrap_or_default()).pop(),
                any_formed,
                dropped,
            }
        })
        .collect())
}
