use std::collections::HashMap;

use super::*;
use crate::statistics::types::Ratio;

const A: i64 = 10;
const B: i64 = 20;

fn key(m: &str) -> SeriesKey {
    (1, 1, m.to_owned())
}

fn game(id: i64, m: &str, number: i16, winner: i64, map: i64, best_of: i16) -> Game {
    Game {
        id,
        series: key(m),
        number,
        side_a: A,
        side_b: B,
        winner,
        map: Some(map),
        frags: Some((15, 10)),
        best_of,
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

fn champion_step(m: &str, kind: Kind, team: i64, champion: i64, game: Option<i16>) -> VetoRow {
    VetoRow {
        champion: Some(champion),
        pick_game: game,
        ..row(m, kind, Some(team))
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

fn map<'a>(stats: &'a Statistics, slug: &str) -> &'a MapStatistics {
    stats.maps.iter().find(|m| m.slug == slug).unwrap()
}

/// Melhor de 3 no pool 1..=5: A bane 1, B bane 2, A escolhe 3, B escolhe 4,
/// sobra 5. A vence o 3 (escolha dele), A vence o 4 (escolha de B), 2–0.
fn bo3() -> (Vec<Game>, Vec<Series>, Vec<VetoRow>, Pools) {
    let games = vec![game(1, "s", 1, A, 3, 3), game(2, "s", 2, A, 4, 3)];
    let series = vec![Series {
        key: key("s"),
        best_of: 3,
        winner: Some(A),
        wins: Some((2, 0)),
    }];
    let veto = vec![
        row("s", Kind::Begin, None),
        map_step("s", Kind::Ban, A, 1),
        map_step("s", Kind::Ban, B, 2),
        map_step("s", Kind::Pick, A, 3),
        map_step("s", Kind::Pick, B, 4),
    ];
    let pools = HashMap::from([(1, vec![1, 2, 3, 4, 5])]);
    (games, series, veto, pools)
}

#[test]
fn veto_counts_picks_bans_and_who_wins_their_pick() {
    let (games, series, veto, pools) = bo3();
    let s = overall(&games, &series, &veto, &pools, &names(5), &HashMap::new());
    assert_eq!(s.summary.map_veto_series, 1);
    let m3 = map(&s, "m3");
    assert_eq!(
        (m3.played, m3.picked, m3.picker_games, m3.picker_wins),
        (1, 1, 1, 1)
    );
    let m4 = map(&s, "m4");
    assert_eq!((m4.picker_games, m4.picker_wins), (1, 0));
    assert_eq!(map(&s, "m1").banned, 1);
    // O 5 sobrou, mas a série acabou antes: não foi decisivo.
    let m5 = map(&s, "m5");
    assert_eq!((m5.played, m5.deciders, m5.veto_series), (0, 0, 1));
    assert_eq!(m3.avg_frags, Some(25.0));
    assert_eq!(m3.avg_margin, Some(5.0));
    // Do mais jogado ao menos, depois o mais banido, depois o nome.
    let order: Vec<&str> = s.maps.iter().map(|m| m.slug.as_str()).collect();
    assert_eq!(order, ["m3", "m4", "m1", "m2", "m5"]);
}

#[test]
fn the_unpicked_map_of_an_odd_series_is_the_decider() {
    let (mut games, _, veto, pools) = bo3();
    games.push(game(3, "s", 3, B, 5, 3));
    let s = overall(&games, &[], &veto, &pools, &names(5), &HashMap::new());
    assert_eq!(map(&s, "m5").deciders, 1);
    // Na série par, o mapa sem pick não é decisivo.
    let even = vec![game(1, "s", 1, A, 5, 2)];
    let s = overall(&even, &[], &veto, &pools, &names(5), &HashMap::new());
    assert_eq!(map(&s, "m5").deciders, 0);
}

#[test]
fn undo_takes_back_the_last_step_of_the_current_game_only() {
    let veto = vec![
        row("s", Kind::Begin, None),
        map_step("s", Kind::Ban, A, 1),
        map_step("s", Kind::Ban, B, 2),
        row("s", Kind::Undo, None),
        map_step("s", Kind::Ban, B, 3),
        row("s", Kind::Game, None),
        // Nada a desfazer depois do começo da partida 2.
        row("s", Kind::Undo, None),
    ];
    let s = overall(&[], &[], &veto, &Pools::new(), &names(3), &HashMap::new());
    assert_eq!(map(&s, "m1").banned, 1);
    assert!(s.maps.iter().all(|m| m.slug != "m2"));
    assert_eq!(map(&s, "m3").banned, 1);
}

#[test]
fn a_champion_counts_only_in_a_played_game() {
    let (games, series, mut veto, pools) = bo3();
    veto.extend([
        champion_step("s", Kind::Ban, A, 7, None),
        champion_step("s", Kind::Pick, A, 8, Some(1)),
        champion_step("s", Kind::Pick, B, 9, Some(1)),
        // A partida 3 não aconteceu.
        champion_step("s", Kind::Pick, A, 9, Some(3)),
    ]);
    let s = overall(&games, &series, &veto, &pools, &names(5), &names(9));
    assert_eq!(s.summary.champion_draft_series, 1);
    let by: HashMap<&str, (i32, i32, i32)> = s
        .champions
        .iter()
        .map(|c| (c.slug.as_str(), (c.picked, c.wins, c.banned)))
        .collect();
    assert_eq!(by["m8"], (1, 1, 0));
    assert_eq!(by["m9"], (1, 0, 0));
    assert_eq!(by["m7"], (0, 0, 1));
}

#[test]
fn summary_counts_walkovers_full_series_comebacks_and_scores() {
    let series = vec![
        Series {
            key: key("a"),
            best_of: 3,
            winner: Some(A),
            wins: Some((2, 1)),
        },
        Series {
            key: key("b"),
            best_of: 3,
            winner: Some(A),
            wins: Some((2, 0)),
        },
        Series {
            key: key("c"),
            best_of: 3,
            winner: Some(B),
            wins: Some((1, 2)),
        },
        Series {
            key: key("w"),
            best_of: 3,
            winner: Some(B),
            wins: None,
        },
        Series {
            key: key("e"),
            best_of: 2,
            winner: None,
            wins: Some((1, 1)),
        },
    ];
    // Na "a", A perdeu o mapa 1 e virou; na "c", B venceu o 1.
    let games = vec![
        game(1, "a", 1, B, 1, 3),
        game(2, "b", 1, A, 1, 3),
        game(3, "c", 1, B, 1, 3),
    ];
    let s = overall(
        &games,
        &series,
        &[],
        &Pools::new(),
        &names(1),
        &HashMap::new(),
    )
    .summary;
    assert_eq!((s.series, s.walkovers, s.games), (5, 1, 3));
    assert_eq!(s.full_length, Ratio { count: 2, of: 3 });
    assert_eq!(s.comebacks, Ratio { count: 1, of: 3 });
    let scores: Vec<(i16, i16, i32)> = s
        .scores
        .iter()
        .map(|x| (x.winner, x.loser, x.count))
        .collect();
    assert_eq!(scores, [(2, 1, 2), (2, 0, 1), (1, 1, 1)]);
}

#[test]
fn a_team_sees_its_picks_bans_and_what_the_opponent_banned() {
    let (games, _, mut veto, _) = bo3();
    veto.push(champion_step("s", Kind::Ban, B, 7, None));
    veto.push(champion_step("s", Kind::Pick, A, 8, Some(2)));
    let sides = HashMap::from([(key("s"), (A, B))]);
    let f = focused(&Focus::Team(A), &games, &veto, &sides, &names(5), &names(8));
    let by: HashMap<&str, &FocusMap> = f.maps.iter().map(|m| (m.slug.as_str(), m)).collect();
    assert_eq!((by["m3"].played, by["m3"].wins, by["m3"].picked), (1, 1, 1));
    assert_eq!((by["m1"].banned, by["m2"].banned_against), (1, 1));
    assert_eq!(by["m4"].picked, 0);
    let champs: HashMap<&str, &FocusChampion> =
        f.champions.iter().map(|c| (c.slug.as_str(), c)).collect();
    assert_eq!((champs["m8"].picked, champs["m8"].wins), (1, 1));
    assert_eq!(champs["m7"].banned_against, 1);
}

#[test]
fn a_person_counts_only_own_champion_picks_in_a_team() {
    let (games, _, _, _) = bo3();
    let veto = vec![
        VetoRow {
            player: Some(100),
            ..champion_step("s", Kind::Pick, A, 8, Some(1))
        },
        VetoRow {
            player: Some(101),
            ..champion_step("s", Kind::Pick, A, 9, Some(1))
        },
    ];
    let lineup = HashMap::from([(1, A), (2, A)]);
    let focus = Focus::Person { user: 100, lineup };
    let f = focused(&focus, &games, &veto, &HashMap::new(), &names(5), &names(9));
    let slugs: Vec<&str> = f.champions.iter().map(|c| c.slug.as_str()).collect();
    assert_eq!(slugs, ["m8"]);
    assert_eq!(f.maps.iter().map(|m| m.played).sum::<i32>(), 2);
}

#[test]
fn a_corrected_pick_counts_as_the_champion_that_played() {
    let (games, series, mut veto, pools) = bo3();
    veto.push(champion_step("s", Kind::Pick, A, 7, Some(1)));
    veto.push(champion_step("s", Kind::Pick, B, 8, Some(1)));
    veto.push(VetoRow {
        player: Some(100),
        ..champion_step("s", Kind::Pick, A, 7, Some(2))
    });
    let played = [
        // O duelo pelo lado; nos times, só o pick do mesmo jogador.
        Played {
            series: key("s"),
            number: 1,
            team: A,
            player: None,
            champion: 9,
        },
        Played {
            series: key("s"),
            number: 2,
            team: A,
            player: Some(101),
            champion: 9,
        },
    ];
    correct(&mut veto, &played);
    let champions: Vec<i64> = veto.iter().filter_map(|r| r.champion).collect();
    assert_eq!(champions, [9, 8, 7]);
    let s = overall(&games, &series, &veto, &pools, &names(5), &names(9));
    let picked: HashMap<&str, (i32, i32)> = s
        .champions
        .iter()
        .map(|c| (c.slug.as_str(), (c.picked, c.wins)))
        .collect();
    assert_eq!(picked["m9"], (1, 1));
    assert_eq!(picked["m7"], (1, 1));
}
