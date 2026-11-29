//! A contagem pura: o que monta cada caso aqui; os casos, por assunto.

mod champions;
mod filters;
mod highlights;
mod series;
mod veto;

use std::collections::HashMap;

use chrono::{DateTime, Utc};

use super::*;
use crate::statistics::types::{ChampionStatistics, MapStatistics, Statistics};

const A: i64 = 10;
const B: i64 = 20;
/// O jogador do time A e o do B no duelo (nos times, 101 e 201 também).
const PA: i64 = 100;
const PB: i64 = 200;

fn key(m: &str) -> SeriesKey {
    (1, 1, m.to_owned())
}

fn at(minute: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(minute * 60, 0).unwrap()
}

/// O mapa `number` da série `m` na arena `map`, com placar `frags` (a, b);
/// o vencedor sai do placar (no empate ou sem placar, `winner`).
fn game(id: i64, m: &str, number: i16, winner: i64, map: i64, frags: Option<(i16, i16)>) -> Game {
    Game {
        id,
        series: key(m),
        number,
        side_a: A,
        side_b: B,
        winner,
        map: Some(map),
        frags,
        at: at(id),
    }
}

/// Um mapa com o placar de quem venceu 15–10.
fn won(id: i64, m: &str, number: i16, winner: i64, map: i64) -> Game {
    let frags = if winner == A { (15, 10) } else { (10, 15) };
    game(id, m, number, winner, map, Some(frags))
}

fn series(m: &str, best_of: i16, winner: Option<i64>, wins: Option<(i16, i16)>) -> Series {
    Series {
        key: key(m),
        best_of,
        side_a: A,
        side_b: B,
        winner,
        wins,
    }
}

fn row(m: &str, kind: Kind, team: Option<i64>) -> VetoRow {
    VetoRow {
        series: key(m),
        kind,
        team,
        map: None,
        champion: None,
        pick_game: None,
        player: None,
    }
}

fn map_step(m: &str, kind: Kind, team: i64, map: i64) -> VetoRow {
    VetoRow {
        map: Some(map),
        ..row(m, kind, Some(team))
    }
}

fn champion_ban(m: &str, team: i64, champion: i64) -> VetoRow {
    VetoRow {
        champion: Some(champion),
        ..row(m, Kind::Ban, Some(team))
    }
}

/// O pick de `champion` para o mapa `game`; `player` só nos times.
fn champion_pick(m: &str, team: i64, champion: i64, game: i16, player: Option<i64>) -> VetoRow {
    VetoRow {
        champion: Some(champion),
        pick_game: Some(game),
        player,
        ..row(m, Kind::Pick, Some(team))
    }
}

fn names(n: i64) -> HashMap<i64, Named> {
    (1..=n)
        .map(|i| {
            (
                i,
                Named {
                    slug: format!("m{i}"),
                    name: format!("M{i}"),
                },
            )
        })
        .collect()
}

fn person(user: i64) -> PersonLabel {
    PersonLabel {
        user_id: user,
        nickname: format!("P{user}"),
        avatar_url: None,
        active: true,
    }
}

/// Um caso: o que a contagem lê. No duelo, `duel_lineups` põe PA no lado A
/// e PB no B de cada mapa.
#[derive(Default)]
struct Case {
    games: Vec<Game>,
    series: Vec<Series>,
    veto: Vec<VetoRow>,
    played: Vec<Played>,
    lineups: Vec<Appearance>,
    pools: Pools,
    ratings: HashMap<(i64, i64), i32>,
    duel: bool,
}

impl Case {
    fn duel(games: Vec<Game>, series: Vec<Series>, veto: Vec<VetoRow>) -> Self {
        let mut case = Self {
            games,
            series,
            veto,
            duel: true,
            ..Self::default()
        };
        case.lineups = case
            .games
            .iter()
            .flat_map(|g| {
                [
                    Appearance {
                        game: g.id,
                        team: A,
                        user: PA,
                    },
                    Appearance {
                        game: g.id,
                        team: B,
                        user: PB,
                    },
                ]
            })
            .collect();
        case
    }

    fn input(&self) -> Input<'_> {
        Input {
            games: &self.games,
            series: &self.series,
            veto: &self.veto,
            played: &self.played,
            lineups: &self.lineups,
            pools: &self.pools,
            ratings: &self.ratings,
            duel: self.duel,
        }
    }

    fn count(&self, filter: Filter) -> (Statistics, Picks) {
        let people: HashMap<i64, PersonLabel> = [PA, PA + 1, PB, PB + 1]
            .into_iter()
            .map(|u| (u, person(u)))
            .collect();
        let (maps, champions) = (names(9), names(20));
        let names = Names {
            maps: &maps,
            champions: &champions,
            people: &people,
        };
        count(&self.input(), &filter, &names)
    }

    fn stats(&self, filter: Filter) -> Statistics {
        self.count(filter).0
    }
}

fn by_who(who: Who) -> Filter {
    Filter {
        who: Some(who),
        ..Filter::default()
    }
}

fn map<'a>(stats: &'a Statistics, slug: &str) -> &'a MapStatistics {
    stats
        .maps
        .maps
        .iter()
        .find(|m| m.slug == slug)
        .unwrap_or_else(|| panic!("{slug} fora de {:?}", stats.maps.maps))
}

fn champion<'a>(stats: &'a Statistics, slug: &str) -> &'a ChampionStatistics {
    stats
        .champions
        .champions
        .iter()
        .find(|c| c.slug == slug)
        .unwrap_or_else(|| panic!("{slug} fora de {:?}", stats.champions.champions))
}

/// Melhor de 3 no pool 1..=5: A bane 1, B bane 2, A escolhe 3, B escolhe 4,
/// sobra 5. A vence o 3 (escolha dele) e o 4 (escolha de B): 2–0.
fn bo3() -> Case {
    let mut case = Case::duel(
        vec![won(1, "s", 1, A, 3), won(2, "s", 2, A, 4)],
        vec![series("s", 3, Some(A), Some((2, 0)))],
        vec![
            row("s", Kind::Begin, None),
            map_step("s", Kind::Ban, A, 1),
            map_step("s", Kind::Ban, B, 2),
            map_step("s", Kind::Pick, A, 3),
            map_step("s", Kind::Pick, B, 4),
        ],
    );
    case.pools = HashMap::from([(1, vec![1, 2, 3, 4, 5])]);
    case
}
