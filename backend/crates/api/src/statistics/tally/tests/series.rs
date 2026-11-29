use super::*;
use crate::statistics::types::Ratio;

#[test]
fn summary_counts_walkovers_full_series_comebacks_and_scores() {
    // Na "a", A perdeu o mapa 1 e virou; na "c", B venceu o 1.
    let case = Case::duel(
        vec![
            won(1, "a", 1, B, 1),
            won(2, "b", 1, A, 1),
            won(3, "c", 1, B, 1),
        ],
        vec![
            series("a", 3, Some(A), Some((2, 1))),
            series("b", 3, Some(A), Some((2, 0))),
            series("c", 3, Some(B), Some((1, 2))),
            series("w", 3, Some(B), None),
            series("e", 2, None, Some((1, 1))),
        ],
        Vec::new(),
    );
    let s = case.stats(Filter::default()).summary;
    assert_eq!((s.series, s.walkovers, s.games), (5, 1, 3));
    assert_eq!(s.full_length, Ratio { count: 2, of: 3 });
    assert_eq!(s.comebacks, Ratio { count: 1, of: 3 });
    let scores: Vec<(i16, i16, i32)> = s
        .scores
        .iter()
        .map(|x| (x.winner, x.loser, x.count))
        .collect();
    assert_eq!(scores, [(2, 1, 2), (2, 0, 1), (1, 1, 1)]);
    assert!(s.record.is_none());
}

/// Três md1: na `f`, A (1600) vence B (1500); na `z`, A (1500) vence B
/// (1550); na `n`, B não tem rating (o torneio não contava).
fn rated() -> Case {
    let mut case = Case::duel(
        vec![
            won(1, "f", 1, A, 1),
            won(2, "z", 1, A, 1),
            won(3, "n", 1, A, 1),
        ],
        vec![
            series("f", 1, Some(A), Some((1, 0))),
            series("z", 1, Some(A), Some((1, 0))),
            series("n", 1, Some(A), Some((1, 0))),
        ],
        Vec::new(),
    );
    case.ratings = HashMap::from([
        ((1, PA), 1600),
        ((1, PB), 1500),
        ((2, PA), 1500),
        ((2, PB), 1550),
        ((3, PA), 1500),
    ]);
    case
}

#[test]
fn the_favorite_is_the_side_with_the_higher_rating_before_game_one() {
    let s = rated().stats(Filter::default());
    assert_eq!(s.summary.favorite_wins, Ratio { count: 1, of: 2 });
    let (_, picks) = rated().count(Filter::default());
    let upset = picks.upset.unwrap();
    assert_eq!((upset.series.2.as_str(), upset.value), ("z", 50));
    assert_eq!((upset.a.rating, upset.b.rating), (Some(1500), Some(1550)));
    assert!(upset.a.won && !upset.a.focus);
    // Com B como filtro, a zebra é só a que ele venceu: nenhuma.
    assert!(rated().count(by_who(Who::Team(B))).1.upset.is_none());
}

#[test]
fn a_team_rating_is_the_average_of_the_lineup() {
    let mut case = tdm_rated();
    assert_eq!(
        case.stats(Filter::default()).summary.favorite_wins,
        Ratio { count: 0, of: 1 }
    );
    // Sem o rating de um jogador, a série fica de fora.
    case.ratings.remove(&(1, PB + 1));
    assert_eq!(
        case.stats(Filter::default()).summary.favorite_wins,
        Ratio { count: 0, of: 0 }
    );
}

/// TDM: A (1500 e 1600: 1550) vence B (1500 e 1700: 1600).
fn tdm_rated() -> Case {
    let mut case = Case {
        games: vec![won(1, "t", 1, A, 1)],
        series: vec![series("t", 1, Some(A), Some((1, 0)))],
        ..Case::default()
    };
    case.lineups = [(A, PA), (A, PA + 1), (B, PB), (B, PB + 1)]
        .into_iter()
        .map(|(team, user)| Appearance {
            game: 1,
            team,
            user,
        })
        .collect();
    case.ratings = HashMap::from([
        ((1, PA), 1500),
        ((1, PA + 1), 1600),
        ((1, PB), 1500),
        ((1, PB + 1), 1700),
    ]);
    case
}

#[test]
fn first_games_are_the_lowest_number_of_each_series() {
    let games = vec![
        won(5, "a", 2, A, 1),
        won(4, "a", 1, A, 2),
        won(7, "b", 1, B, 1),
    ];
    let mut first = first_games(&games);
    first.sort_unstable();
    assert_eq!(first, [4, 7]);
}
