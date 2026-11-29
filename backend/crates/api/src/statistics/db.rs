use std::collections::HashMap;

use sqlx::PgPool;

use super::tally::{self, Game, Kind, Named, Played, Pools, Series, SeriesKey, VetoRow};
use crate::{tenants::TenantId, tournaments::TournamentId};

/// O que a contagem lê de um conjunto de torneios (ou de uma fase).
pub struct Loaded {
    pub games: Vec<Game>,
    pub series: Vec<Series>,
    pub veto: Vec<VetoRow>,
    pub pools: Pools,
    /// Os dois times de cada série que aparece em algum lugar.
    pub sides: HashMap<SeriesKey, (i64, i64)>,
}

/// Mapas confirmados por modalidade (jogadores por time) nos torneios
/// iniciados do tenant, com as modalidades sem mapa também.
pub async fn tenant_sizes(db: &PgPool, tenant: TenantId) -> Result<Vec<(i16, i64)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select t.team_size, count(g.id) as "games!"
           from tournaments t
           left join match_games g on g.tournament_id = t.id and g.status = 'confirmed'
           where t.tenant_id = $1 and t.status in ('in_progress', 'finished')
           group by t.team_size
           order by t.team_size"#,
        tenant.get()
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.team_size, r.games)).collect())
}

/// Os torneios iniciados do tenant numa modalidade.
pub async fn tenant_tournaments(
    db: &PgPool,
    tenant: TenantId,
    team_size: i16,
) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select id from tournaments
           where tenant_id = $1 and team_size = $2 and status in ('in_progress', 'finished')"#,
        tenant.get(),
        team_size
    )
    .fetch_all(db)
    .await
}

/// Mapas confirmados de `user` por modalidade no tenant.
pub async fn member_sizes(
    db: &PgPool,
    tenant: TenantId,
    user: i64,
) -> Result<Vec<(i16, i64)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select t.team_size, count(*) as "games!"
           from tournaments t
           join match_game_players p on p.tournament_id = t.id and p.user_id = $2
           join match_games g on g.id = p.game_id
           where t.tenant_id = $1 and g.status = 'confirmed'
           group by t.team_size
           order by t.team_size"#,
        tenant.get(),
        user
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.team_size, r.games)).collect())
}

/// As fases do torneio com algum mapa confirmado ou série decidida.
pub async fn played_stages(db: &PgPool, tournament: TournamentId) -> Result<Vec<i16>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select stage as "stage!" from match_games where tournament_id = $1 and status = 'confirmed'
           union
           select stage from match_results where tournament_id = $1 and status = 'confirmed'
           order by 1"#,
        tournament.get()
    )
    .fetch_all(db)
    .await
}

fn key(tournament: i64, stage: i16, match_key: String) -> SeriesKey {
    (tournament, stage, match_key)
}

/// Mapas confirmados, séries decididas, o histórico do veto (com os picks
/// que a organização corrigiu trocados pelo campeão que jogou) e os pools dos
/// torneios `tournaments` (só da fase `stage`, se vier).
pub async fn load(
    db: &PgPool,
    tournaments: &[i64],
    stage: Option<i16>,
) -> Result<Loaded, sqlx::Error> {
    let game_rows = sqlx::query!(
        r#"select g.id, g.tournament_id, g.stage, g.match_key, g.number, g.side_a, g.side_b,
                  g.winner, g.map_id, g.a_frags, g.b_frags,
                  coalesce(r.best_of, s.best_of) as "best_of!"
           from match_games g
           join tournament_stages s on s.tournament_id = g.tournament_id and s.position = g.stage
           left join match_results r
                  on r.tournament_id = g.tournament_id and r.stage = g.stage
                 and r.match_key = g.match_key
           where g.tournament_id = any($1) and ($2::smallint is null or g.stage = $2)
             and g.status = 'confirmed'
           order by g.tournament_id, g.stage, g.match_key, g.number"#,
        tournaments,
        stage
    )
    .fetch_all(db)
    .await?;
    let series_rows = sqlx::query!(
        r#"select tournament_id, stage, match_key, best_of, winner, a_wins, b_wins, side_a, side_b
           from match_results
           where tournament_id = any($1) and ($2::smallint is null or stage = $2)
             and status = 'confirmed'"#,
        tournaments,
        stage
    )
    .fetch_all(db)
    .await?;
    let veto_rows = sqlx::query!(
        r#"select tournament_id, stage, match_key, side_a, side_b, kind, side, map_id,
                  champion_id, pick_game, player_id
           from match_veto_events
           where tournament_id = any($1) and ($2::smallint is null or stage = $2)
             and kind in ('begin', 'game', 'ban', 'pick', 'vote', 'undo')
           order by id"#,
        tournaments,
        stage
    )
    .fetch_all(db)
    .await?;
    let played_rows = sqlx::query!(
        r#"select g.tournament_id, g.stage, g.match_key, g.number,
                  case when c.side = 'a' then g.side_a else g.side_b end as "team!",
                  c.player_id, c.champion_id
           from match_game_champions c
           join match_games g on g.id = c.game_id
           where g.tournament_id = any($1) and ($2::smallint is null or g.stage = $2)
             and g.status = 'confirmed'"#,
        tournaments,
        stage
    )
    .fetch_all(db)
    .await?;
    let pool_rows = sqlx::query!(
        r#"select m.tournament_id, m.map_id
           from tournament_maps m
           join tournaments t on t.id = m.tournament_id
           where m.tournament_id = any($1) and t.map_mode <> 'off'"#,
        tournaments
    )
    .fetch_all(db)
    .await?;

    let mut sides = HashMap::new();
    let games = game_rows
        .into_iter()
        .map(|r| {
            let series = key(r.tournament_id, r.stage, r.match_key);
            sides.insert(series.clone(), (r.side_a, r.side_b));
            Game {
                id: r.id,
                series,
                number: r.number,
                side_a: r.side_a,
                side_b: r.side_b,
                winner: r.winner,
                map: r.map_id,
                frags: r.a_frags.zip(r.b_frags),
                best_of: r.best_of,
            }
        })
        .collect();
    let series = series_rows
        .into_iter()
        .map(|r| {
            let k = key(r.tournament_id, r.stage, r.match_key);
            sides.insert(k.clone(), (r.side_a, r.side_b));
            Series {
                key: k,
                best_of: r.best_of,
                winner: r.winner,
                wins: r.a_wins.zip(r.b_wins),
            }
        })
        .collect();
    let mut veto: Vec<VetoRow> = veto_rows
        .into_iter()
        .filter_map(|r| {
            let kind = match r.kind.as_str() {
                "begin" => Kind::Begin,
                "game" => Kind::Game,
                "ban" => Kind::Ban,
                "pick" => Kind::Pick,
                "vote" => Kind::Vote,
                "undo" => Kind::Undo,
                _ => return None,
            };
            let team = match r.side.as_deref() {
                Some("a") => Some(r.side_a),
                Some("b") => Some(r.side_b),
                _ => None,
            };
            let series = key(r.tournament_id, r.stage, r.match_key);
            sides.entry(series.clone()).or_insert((r.side_a, r.side_b));
            Some(VetoRow {
                series,
                kind,
                team,
                map: r.map_id,
                champion: r.champion_id,
                pick_game: r.pick_game,
                player: r.player_id,
            })
        })
        .collect();
    let played: Vec<Played> = played_rows
        .into_iter()
        .map(|r| Played {
            series: key(r.tournament_id, r.stage, r.match_key),
            number: r.number,
            team: r.team,
            player: r.player_id,
            champion: r.champion_id,
        })
        .collect();
    tally::correct(&mut veto, &played);
    let mut pools: Pools = HashMap::new();
    for r in pool_rows {
        pools.entry(r.tournament_id).or_default().push(r.map_id);
    }
    Ok(Loaded {
        games,
        series,
        veto,
        pools,
        sides,
    })
}

/// O time de `user` em cada mapa que ele jogou nos torneios `tournaments`.
pub async fn lineup(
    db: &PgPool,
    tournaments: &[i64],
    user: i64,
) -> Result<HashMap<i64, i64>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select p.game_id,
                  case when p.side = 'a' then g.side_a else g.side_b end as "team!"
           from match_game_players p
           join match_games g on g.id = p.game_id
           where p.tournament_id = any($1) and p.user_id = $2"#,
        tournaments,
        user
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.game_id, r.team)).collect())
}

/// Os nomes de todos os mapas e de todos os campeões (tabelas pequenas, do site).
pub async fn names(db: &PgPool) -> Result<(HashMap<i64, Named>, HashMap<i64, Named>), sqlx::Error> {
    let maps = sqlx::query!("select id, slug, name from maps")
        .fetch_all(db)
        .await?;
    let champions = sqlx::query!("select id, slug, name from champions")
        .fetch_all(db)
        .await?;
    Ok((
        maps.into_iter()
            .map(|r| {
                (
                    r.id,
                    Named {
                        slug: r.slug,
                        name: r.name,
                    },
                )
            })
            .collect(),
        champions
            .into_iter()
            .map(|r| {
                (
                    r.id,
                    Named {
                        slug: r.slug,
                        name: r.name,
                    },
                )
            })
            .collect(),
    ))
}
