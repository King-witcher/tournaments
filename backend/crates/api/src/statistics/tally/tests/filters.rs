use super::*;

/// Duas séries de duelo: a `s` do `bo3` (A 2–0, com A jogando 9 nos dois
/// mapas e B jogando 10) e a `r`, md1 no mapa 3 sem placar, vencida por B,
/// com 9 dos dois lados; e um W.O. de A.
fn two_series() -> Case {
    let mut case = bo3();
    case.veto.extend([
        champion_pick("s", A, 9, 1, None),
        champion_pick("s", B, 10, 1, None),
        champion_pick("s", A, 9, 2, None),
        champion_pick("s", B, 10, 2, None),
        champion_pick("r", A, 9, 1, None),
        champion_pick("r", B, 9, 1, None),
    ]);
    let mut r = Case::duel(
        vec![game(3, "r", 1, B, 3, None)],
        vec![
            series("r", 1, Some(B), Some((0, 1))),
            series("w", 1, Some(A), None),
        ],
        Vec::new(),
    );
    case.games.append(&mut r.games);
    case.series.append(&mut r.series);
    case.lineups.append(&mut r.lineups);
    case
}

#[test]
fn filters_combine_over_the_whole_answer() {
    let case = two_series();
    let all = case.stats(Filter::default());
    assert_eq!((all.summary.series, all.summary.walkovers), (3, 1));
    assert_eq!(all.summary.games, 3);

    // Mapa 3: dois mapas, um sem placar (fora das somas de frags).
    let s = case.stats(Filter {
        map: Some(3),
        ..Filter::default()
    });
    assert_eq!(
        (s.summary.games, s.summary.series, s.summary.walkovers),
        (2, 2, 0)
    );
    let m3 = map(&s, "m3");
    assert_eq!((m3.played, m3.scored, m3.frags), (2, 1, 25));

    // Mapa 3 e campeão 9: os dois mapas (o da `r` em espelho), do lado de
    // quem jogou 9; só o da `s` entra na taxa.
    let s = case.stats(Filter {
        map: Some(3),
        champion: Some(9),
        ..Filter::default()
    });
    let m3 = map(&s, "m3");
    assert_eq!((m3.played, m3.side_games, m3.side_wins), (2, 1, 1));
    // Sem o veto (filtro de campeão), só os mapas jogados aparecem.
    assert_eq!(s.maps.maps.len(), 1);

    // E o jogador B por cima: no mapa 3, ele só jogou 9 na `r`, em espelho.
    let s = case.stats(Filter {
        who: Some(Who::Person(PB)),
        map: Some(3),
        champion: Some(9),
    });
    assert_eq!(s.summary.games, 1);
    let record = s.summary.record.clone().unwrap();
    assert_eq!((record.series_lost, record.series_won), (0, 1));
    assert_eq!((record.games_won, record.games_lost), (0, 0));
    assert_eq!(map(&s, "m3").side_scored, 0);
}

#[test]
fn a_team_has_its_walkovers_and_a_person_only_the_series_with_a_lineup() {
    let case = two_series();
    let s = case.stats(by_who(Who::Team(A)));
    assert_eq!((s.summary.series, s.summary.walkovers), (3, 1));
    let record = s.summary.record.clone().unwrap();
    assert_eq!(
        (record.series_won, record.series_lost, record.series_drawn),
        (2, 1, 0)
    );
    assert_eq!((record.games_won, record.games_lost), (2, 1));
    let scores: Vec<(i16, i16, i32)> = record
        .scores
        .iter()
        .map(|x| (x.won, x.lost, x.count))
        .collect();
    assert_eq!(scores, [(2, 0, 1)]);

    let s = case.stats(by_who(Who::Person(PA)));
    assert_eq!((s.summary.series, s.summary.walkovers), (2, 0));
    // Os mapas do lado dele, e as séries dele no veto.
    let m3 = map(&s, "m3");
    assert_eq!((m3.played, m3.side_games, m3.side_wins), (2, 2, 1));
    assert_eq!(m3.side_picked, 1);
    // Quem não jogou nada não tem nada.
    let s = case.stats(by_who(Who::Person(999)));
    assert_eq!(
        (s.summary.games, s.summary.series, s.maps.veto_series),
        (0, 0, 0)
    );
}

#[test]
fn present_lists_what_appears_and_narrows_to_a_person() {
    let mut case = two_series();
    case.veto.push(champion_ban("s", B, 15));
    case.veto.push(map_step("r", Kind::Ban, A, 6));
    let input = case.input();
    let all = present(&input, None);
    let mut maps: Vec<i64> = all.maps.iter().copied().collect();
    maps.sort_unstable();
    assert_eq!(maps, [1, 2, 3, 4, 6]);
    let mut champions: Vec<i64> = all.champions.iter().copied().collect();
    champions.sort_unstable();
    assert_eq!(champions, [9, 10, 15]);
    assert_eq!(all.people.len(), 2);
    assert!(present(&input, Some(Who::Person(999))).maps.is_empty());
}
