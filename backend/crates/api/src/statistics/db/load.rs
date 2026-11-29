//! O que a contagem lê de um conjunto de torneios (ou de uma fase deles).

use std::collections::HashMap;

use sqlx::PgPool;

use crate::statistics::tally::{Appearance, Game, Kind, Played, Pools, Series, SeriesKey, VetoRow};

pub struct Loaded {
    pub games: Vec<Game>,
    pub series: Vec<Series>,
    pub veto: Vec<VetoRow>,
    pub played: Vec<Played>,
    pub lineups: Vec<Appearance>,
    pub pools: Pools,
}

fn key(tournament: i64, stage: i16, match_key: String) -> SeriesKey {
    (tournament, stage, match_key)
}

/// Mapas confirmados (com a escalação), séries decididas, o histórico do
/// veto, os campeões que a organização corrigiu e os pools dos torneios
/// `tournaments` (só da fase `stage`, se vier).
pub async fn load(
    db: &PgPool,
    tournaments: &[i64],
    stage: Option<i16>,
) -> Result<Loaded, sqlx::Error> {
    let game_rows = sqlx::query!(
        r#"select g.id, g.tournament_id, g.stage, g.match_key, g.number, g.side_a, g.side_b,
                  g.winner, g.map_id, g.a_frags, g.b_frags,
                  coalesce(g.confirmed_at, g.reported_at) as "at!"
           from match_games g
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
    let lineup_rows = sqlx::query!(
        r#"select p.game_id, p.user_id,
                  case when p.side = 'a' then g.side_a else g.side_b end as "team!"
           from match_game_players p
           join match_games g on g.id = p.game_id
           where p.tournament_id = any($1) and ($2::smallint is null or g.stage = $2)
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

    let games = game_rows
        .into_iter()
        .map(|r| Game {
            id: r.id,
            series: key(r.tournament_id, r.stage, r.match_key),
            number: r.number,
            side_a: r.side_a,
            side_b: r.side_b,
            winner: r.winner,
            map: r.map_id,
            frags: r.a_frags.zip(r.b_frags),
            at: r.at,
        })
        .collect();
    let series = series_rows
        .into_iter()
        .map(|r| Series {
            key: key(r.tournament_id, r.stage, r.match_key),
            best_of: r.best_of,
            side_a: r.side_a,
            side_b: r.side_b,
            winner: r.winner,
            wins: r.a_wins.zip(r.b_wins),
        })
        .collect();
    let veto = veto_rows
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
            Some(VetoRow {
                series: key(r.tournament_id, r.stage, r.match_key),
                kind,
                team,
                map: r.map_id,
                champion: r.champion_id,
                pick_game: r.pick_game,
                player: r.player_id,
            })
        })
        .collect();
    let played = played_rows
        .into_iter()
        .map(|r| Played {
            series: key(r.tournament_id, r.stage, r.match_key),
            number: r.number,
            team: r.team,
            player: r.player_id,
            champion: r.champion_id,
        })
        .collect();
    let lineups = lineup_rows
        .into_iter()
        .map(|r| Appearance {
            game: r.game_id,
            team: r.team,
            user: r.user_id,
        })
        .collect();
    let mut pools: Pools = HashMap::new();
    for r in pool_rows {
        pools.entry(r.tournament_id).or_default().push(r.map_id);
    }
    Ok(Loaded {
        games,
        series,
        veto,
        played,
        lineups,
        pools,
    })
}
