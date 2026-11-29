use super::*;

/// (jogado, base da taxa, vitórias).
fn picks(c: &ChampionStatistics) -> (i32, i32, i32) {
    (c.picked, c.decided, c.wins)
}

/// O `bo3` com draft: A bane 7, B bane 8; no mapa 1, A joga 9 e B joga 10
/// (A vence); no mapa 2, os dois jogam 9 (A vence); o pick de A para o mapa
/// 3, que não aconteceu, é 11.
fn drafted() -> Case {
    let mut case = bo3();
    case.veto.extend([
        champion_ban("s", A, 7),
        champion_ban("s", B, 8),
        champion_pick("s", A, 9, 1, None),
        champion_pick("s", B, 10, 1, None),
        champion_pick("s", A, 9, 2, None),
        champion_pick("s", B, 9, 2, None),
        champion_pick("s", A, 11, 3, None),
    ]);
    case
}

#[test]
fn the_mirror_counts_as_a_pick_but_not_in_the_win_rate() {
    let s = drafted().stats(Filter::default());
    assert_eq!(s.champions.draft_series, 1);
    assert_eq!(picks(champion(&s, "m9")), (3, 1, 1));
    assert_eq!(picks(champion(&s, "m10")), (1, 1, 0));
    // O pick de um mapa que não aconteceu não conta.
    assert!(s.champions.champions.iter().all(|c| c.slug != "m11"));
    let m7 = champion(&s, "m7");
    assert_eq!((m7.banned, m7.first_bans, m7.presence), (1, 1, 1));
    assert_eq!(champion(&s, "m9").presence, 1);
    assert_eq!(s.champions.first_ban_sides, 2);
    // Do mais jogado ao menos, depois a presença, os bans, o nome.
    let order: Vec<&str> = s
        .champions
        .champions
        .iter()
        .map(|c| c.slug.as_str())
        .collect();
    assert_eq!(order, ["m9", "m10", "m7", "m8"]);
}

#[test]
fn a_champion_filter_takes_its_side_and_its_matchups() {
    let s = drafted().stats(Filter {
        champion: Some(9),
        ..Filter::default()
    });
    // Os dois mapas: o 1 do lado de A, o 2 em espelho.
    assert_eq!(s.summary.games, 2);
    assert_eq!(picks(champion(&s, "m9")), (3, 1, 1));
    // O 10, do outro lado do mapa 1, não é do lado da perspectiva.
    assert_eq!(champion(&s, "m10").picked, 0);
    let m3 = map(&s, "m3");
    assert_eq!((m3.side_games, m3.side_wins), (1, 1));
    let m4 = map(&s, "m4");
    assert_eq!((m4.played, m4.side_games), (1, 0));
    // O 9 venceu o 10; o espelho fica fora.
    let vs: Vec<(&str, i32, i32)> = s
        .champions
        .matchups
        .iter()
        .map(|m| (m.slug.as_str(), m.wins, m.losses))
        .collect();
    assert_eq!(vs, [("m10", 1, 0)]);
    // Fora do duelo, nada de confronto.
    let mut tdm = drafted();
    tdm.duel = false;
    assert!(
        tdm.stats(Filter {
            champion: Some(9),
            ..Filter::default()
        })
        .champions
        .matchups
        .is_empty()
    );
}

#[test]
fn with_a_map_filter_the_draft_is_left_out() {
    let s = drafted().stats(Filter {
        map: Some(3),
        ..Filter::default()
    });
    assert_eq!(s.champions.draft_series, 0);
    assert_eq!(
        (champion(&s, "m9").presence, champion(&s, "m9").picked),
        (0, 1)
    );
    assert!(s.champions.champions.iter().all(|c| c.slug != "m7"));
    assert_eq!(s.summary.games, 1);
}

#[test]
fn a_corrected_pick_counts_as_the_champion_that_played() {
    let mut case = drafted();
    case.played = vec![
        // A jogou 12 no mapa 1, não o 9 do draft.
        Played {
            series: key("s"),
            number: 1,
            team: A,
            player: None,
            champion: 12,
        },
        // A correção de um mapa que não aconteceu não conta.
        Played {
            series: key("s"),
            number: 3,
            team: B,
            player: None,
            champion: 13,
        },
    ];
    let s = case.stats(Filter::default());
    assert_eq!(picks(champion(&s, "m12")), (1, 1, 1));
    // O 9 sobrou só no espelho do mapa 2.
    assert_eq!(picks(champion(&s, "m9")), (2, 0, 0));
    assert!(s.champions.champions.iter().all(|c| c.slug != "m13"));
}

/// TDM 2 contra 2 num mapa só: A (100 com 9, 101 com 10) vence B (200 com 9,
/// 201 com 11).
fn tdm() -> Case {
    let mut case = Case {
        games: vec![won(1, "t", 1, A, 3)],
        series: vec![series("t", 1, Some(A), Some((1, 0)))],
        veto: vec![
            champion_pick("t", A, 9, 1, Some(PA)),
            champion_pick("t", A, 10, 1, Some(PA + 1)),
            champion_pick("t", B, 9, 1, Some(PB)),
            champion_pick("t", B, 11, 1, Some(PB + 1)),
        ],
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
    case
}

#[test]
fn in_a_team_game_each_player_picks_and_a_person_counts_only_their_own() {
    let s = tdm().stats(Filter::default());
    assert_eq!(picks(champion(&s, "m9")), (2, 0, 0));
    assert_eq!(picks(champion(&s, "m10")), (1, 1, 1));
    // Os líderes: sem frags no TDM (o placar é do time).
    let p100 = s.players.iter().find(|p| p.player.user_id == PA).unwrap();
    assert_eq!(
        (p100.games, p100.wins, p100.scored, p100.champions),
        (1, 1, 0, 1)
    );

    let s = tdm().stats(by_who(Who::Person(PA)));
    let slugs: Vec<&str> = s
        .champions
        .champions
        .iter()
        .filter(|c| c.picked > 0)
        .map(|c| c.slug.as_str())
        .collect();
    assert_eq!(slugs, ["m9"]);
    assert!(s.players.is_empty());

    // Com o campeão: o 100 jogou 9 em espelho (fora da taxa); o 101 não
    // jogou 9; o time A jogou 10 sem espelho.
    let with = |who, c| Filter {
        who: Some(who),
        champion: Some(c),
        ..Filter::default()
    };
    let s = tdm().stats(with(Who::Person(PA), 9));
    assert_eq!(s.summary.games, 1);
    let record = s.summary.record.unwrap();
    assert_eq!((record.games_won, record.games_lost), (0, 0));
    assert_eq!(tdm().stats(with(Who::Person(PA + 1), 9)).summary.games, 0);
    let s = tdm().stats(with(Who::Team(A), 10));
    assert_eq!(s.summary.record.unwrap().games_won, 1);
    // Os líderes com o campeão: só quem o jogou.
    let s = tdm().stats(Filter {
        champion: Some(9),
        ..Filter::default()
    });
    let mut who: Vec<(i64, i32)> = s
        .players
        .iter()
        .map(|p| (p.player.user_id, p.decided))
        .collect();
    who.sort_unstable();
    assert_eq!(who, [(PA, 0), (PB, 0)]);
}
