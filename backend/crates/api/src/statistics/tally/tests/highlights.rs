use super::*;

/// Uma md5 que A virou de 0–2 (3–2) e uma md3 que B virou de 0–1 (2–1),
/// com placares: 20–5 (A, diferença 15), 10–12 (B, 2, 22 frags), 15–13 (A,
/// 2, 28 frags) e um mapa sem placar.
fn comebacks() -> Case {
    Case::duel(
        vec![
            won(1, "five", 1, B, 1),
            won(2, "five", 2, B, 2),
            game(3, "five", 3, A, 3, Some((20, 5))),
            game(4, "five", 4, A, 4, Some((15, 13))),
            game(5, "five", 5, A, 5, None),
            game(6, "three", 1, A, 1, Some((10, 9))),
            game(7, "three", 2, B, 2, Some((10, 12))),
            won(8, "three", 3, B, 3),
        ],
        vec![
            series("five", 5, Some(A), Some((3, 2))),
            series("three", 3, Some(B), Some((1, 2))),
        ],
        Vec::new(),
    )
}

fn number(h: &Option<HighlightRef>) -> (String, Option<i16>, i32) {
    let h = h.as_ref().unwrap();
    (h.series.2.clone(), h.game, h.value)
}

#[test]
fn game_highlights_pick_the_extremes_and_the_latest_on_a_tie() {
    let (_, p) = comebacks().count(Filter::default());
    assert_eq!(number(&p.biggest_win), ("five".to_owned(), Some(3), 15));
    assert!(p.biggest_loss.is_none());
    // 15–13 e 10–12 empatam na diferença; o de mais frags ganha. E o 10–9
    // é diferença 1, o mais disputado de todos.
    assert_eq!(number(&p.closest), ("three".to_owned(), Some(1), 1));
    assert_eq!(number(&p.most_frags), ("five".to_owned(), Some(4), 28));
    let win = p.biggest_win.unwrap();
    assert_eq!(
        (win.a.score, win.b.score, win.a.won),
        (Some(20), Some(5), true)
    );
    assert_eq!(win.map, Some(3));
    // Os cinco mapas de 15–10 empatados: o mais recente.
    let ties = Case::duel(
        vec![won(1, "a", 1, A, 1), won(2, "b", 1, A, 1)],
        vec![],
        vec![],
    );
    assert_eq!(number(&ties.count(Filter::default()).1.biggest_win).0, "b");
}

#[test]
fn with_a_perspective_the_biggest_win_and_loss_are_its_own() {
    let (_, p) = comebacks().count(by_who(Who::Team(B)));
    // A maior vitória de B: o 15–10 do mapa 1 da md5 (e o 10–15 da md3,
    // mais recente).
    assert_eq!(number(&p.biggest_win), ("three".to_owned(), Some(3), 5));
    assert_eq!(number(&p.biggest_loss), ("five".to_owned(), Some(3), 15));
    let loss = p.biggest_loss.unwrap();
    assert!(loss.b.focus && !loss.a.focus);
}

#[test]
fn the_biggest_comeback_is_the_largest_deficit_the_winner_overturned() {
    let (_, p) = comebacks().count(Filter::default());
    let c = p.comeback.as_ref().unwrap();
    assert_eq!((c.series.2.as_str(), c.value, c.game), ("five", 2, None));
    assert_eq!((c.a.score, c.b.score), (Some(3), Some(2)));
    assert_eq!(c.at, at(5));
    // Com B como filtro, só a virada dele.
    let (_, p) = comebacks().count(by_who(Who::Team(B)));
    assert_eq!(number(&p.comeback), ("three".to_owned(), None, 1));
    assert!(p.upset.is_none());
}
