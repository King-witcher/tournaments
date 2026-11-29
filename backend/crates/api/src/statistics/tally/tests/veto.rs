use super::*;

/// (banido, escolhido, decisivo, sobrou, séries do veto).
fn bar(m: &MapStatistics) -> (i32, i32, i32, i32, i32) {
    (m.banned, m.picked, m.deciders, m.leftover, m.veto_series)
}

#[test]
fn each_pool_map_falls_in_one_part_of_the_bar() {
    let s = bo3().stats(Filter::default());
    assert_eq!(s.maps.veto_series, 1);
    assert_eq!(bar(map(&s, "m1")), (1, 0, 0, 0, 1));
    assert_eq!(bar(map(&s, "m3")), (0, 1, 0, 0, 1));
    assert_eq!(bar(map(&s, "m4")), (0, 1, 0, 0, 1));
    // O 5 sobrou, e a série acabou antes dele.
    assert_eq!(bar(map(&s, "m5")), (0, 0, 0, 1, 1));
    let m3 = map(&s, "m3");
    assert_eq!((m3.played, m3.picker_games, m3.picker_wins), (1, 1, 1));
    let m4 = map(&s, "m4");
    assert_eq!((m4.picker_games, m4.picker_wins), (1, 0));
    assert_eq!((m3.scored, m3.frags, m3.margin), (1, 25, 5));
    // Do mais jogado ao menos, depois o de mais séries do veto, o nome.
    let order: Vec<&str> = s.maps.maps.iter().map(|m| m.slug.as_str()).collect();
    assert_eq!(order, ["m3", "m4", "m1", "m2", "m5"]);

    // Jogado, o que sobrou é o decisivo.
    let mut case = bo3();
    case.games.push(won(3, "s", 3, B, 5));
    case.series = vec![series("s", 3, Some(A), Some((2, 1)))];
    let s = case.stats(Filter::default());
    assert_eq!(bar(map(&s, "m5")), (0, 0, 1, 0, 1));
}

#[test]
fn in_an_even_series_the_unpicked_map_played_counts_as_a_decider() {
    // Melhor de 2: A bane 1, B bane 2, A escolhe 3; o segundo mapa foi o 5,
    // sem pick, e o 4 sobrou.
    let mut case = Case::duel(
        vec![won(1, "e", 1, A, 3), won(2, "e", 2, B, 5)],
        vec![series("e", 2, None, Some((1, 1)))],
        vec![
            map_step("e", Kind::Ban, A, 1),
            map_step("e", Kind::Ban, B, 2),
            map_step("e", Kind::Pick, A, 3),
        ],
    );
    case.pools = HashMap::from([(1, vec![1, 2, 3, 4, 5])]);
    let s = case.stats(Filter::default());
    assert_eq!(bar(map(&s, "m5")), (0, 0, 1, 0, 1));
    assert_eq!(bar(map(&s, "m4")), (0, 0, 0, 1, 1));
    assert_eq!(s.summary.scores[0].winner, 1);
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
    let case = Case::duel(
        vec![won(1, "s", 1, A, 4)],
        vec![series("s", 1, Some(A), Some((1, 0)))],
        veto,
    );
    let s = case.stats(Filter::default());
    assert_eq!(map(&s, "m1").banned, 1);
    assert!(s.maps.maps.iter().all(|m| m.slug != "m2"));
    assert_eq!(map(&s, "m3").banned, 1);
    assert_eq!(map(&s, "m3").first_bans, 1);
}

#[test]
fn only_series_decided_in_the_maps_have_veto() {
    let mut case = bo3();
    // A série em andamento (sem resultado) e o W.O. depois do veto não entram.
    case.series.push(series("w", 3, Some(B), None));
    case.veto.extend([
        map_step("w", Kind::Ban, A, 1),
        map_step("o", Kind::Ban, A, 1),
    ]);
    case.games.push(won(9, "o", 1, A, 3));
    let s = case.stats(Filter::default());
    assert_eq!(s.maps.veto_series, 1);
    assert_eq!(map(&s, "m1").banned, 1);
    // O mapa da série em andamento conta como mapa.
    assert_eq!(map(&s, "m3").played, 2);
}

#[test]
fn the_first_ban_of_each_side_and_what_the_team_did() {
    let mut case = bo3();
    case.veto.push(map_step("s", Kind::Ban, A, 5));
    let s = case.stats(Filter::default());
    assert_eq!(s.maps.first_ban_sides, 2);
    assert_eq!((map(&s, "m1").first_bans, map(&s, "m5").first_bans), (1, 0));
    assert_eq!(map(&s, "m2").first_bans, 1);

    let s = case.stats(by_who(Who::Team(A)));
    assert_eq!(
        (s.maps.first_ban_sides, s.maps.side_first_ban_sides),
        (2, 1)
    );
    let m1 = map(&s, "m1");
    assert_eq!((m1.banned, m1.side_banned, m1.side_first_bans), (1, 1, 1));
    let m2 = map(&s, "m2");
    assert_eq!((m2.banned, m2.side_banned, m2.side_first_bans), (1, 0, 0));
    assert_eq!(map(&s, "m3").side_picked, 1);
    assert_eq!(map(&s, "m4").side_picked, 0);
    // E os mapas do lado dele: venceu o 3 e o 4.
    let m4 = map(&s, "m4");
    assert_eq!((m4.side_games, m4.side_wins, m4.side_frags), (1, 1, 15));
}

#[test]
fn with_a_champion_filter_the_map_veto_is_left_out() {
    let mut case = bo3();
    case.veto.push(champion_pick("s", A, 7, 1, None));
    let s = case.stats(Filter {
        champion: Some(7),
        ..Filter::default()
    });
    assert_eq!(s.maps.veto_series, 0);
    assert!(s.maps.maps.iter().all(|m| m.veto_series == 0));
    // O mapa em que o campeão jogou continua, do lado dele.
    let m3 = map(&s, "m3");
    assert_eq!((m3.played, m3.side_games, m3.side_wins), (1, 1, 1));
}
