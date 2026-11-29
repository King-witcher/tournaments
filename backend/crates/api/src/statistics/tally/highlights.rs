//! Os destaques, como referência (série, mapa, lados por id); `report` põe os
//! times e o torneio. No empate, o mais recente (e, no mesmo instante, o de
//! maior id ou chave, para a escolha não variar).

use std::collections::HashMap;

use chrono::{DateTime, Utc};

use super::{Prepared, Series, SeriesKey, series::ratings, view::View};

/// Um lado de um destaque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefSide {
    pub team: i64,
    pub score: Option<i16>,
    pub won: bool,
    pub rating: Option<i32>,
    pub focus: bool,
}

/// Um destaque, por referência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightRef {
    pub series: SeriesKey,
    /// O número do mapa; `None` nos destaques de série.
    pub game: Option<i16>,
    pub map: Option<i64>,
    pub a: RefSide,
    pub b: RefSide,
    pub value: i32,
    pub at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone)]
pub struct Picks {
    pub biggest_win: Option<HighlightRef>,
    pub biggest_loss: Option<HighlightRef>,
    pub closest: Option<HighlightRef>,
    pub most_frags: Option<HighlightRef>,
    pub upset: Option<HighlightRef>,
    pub comeback: Option<HighlightRef>,
}

impl Picks {
    /// Os destaques que existem.
    pub fn all(&self) -> impl Iterator<Item = &HighlightRef> {
        [
            &self.biggest_win,
            &self.biggest_loss,
            &self.closest,
            &self.most_frags,
            &self.upset,
            &self.comeback,
        ]
        .into_iter()
        .flatten()
    }
}

fn rounded(r: Option<(f64, f64)>) -> (Option<i32>, Option<i32>) {
    match r {
        Some((a, b)) => (Some(a.round() as i32), Some(b.round() as i32)),
        None => (None, None),
    }
}

/// O destaque do mapa `v`.
fn of_game(p: &Prepared, v: &View, value: i32) -> HighlightRef {
    let g = v.game;
    let (fa, fb) = match g.frags {
        Some((a, b)) => (Some(a), Some(b)),
        None => (None, None),
    };
    let series = p.input.series.iter().find(|s| s.key == g.series);
    let (ra, rb) = rounded(series.and_then(|s| ratings(p, s)));
    let side = |team, score, rating| RefSide {
        team,
        score,
        won: g.winner == team,
        rating,
        focus: v.side == Some(team),
    };
    HighlightRef {
        series: g.series.clone(),
        game: Some(g.number),
        map: g.map,
        a: side(g.side_a, fa, ra),
        b: side(g.side_b, fb, rb),
        value,
        at: g.at,
    }
}

/// O destaque da série `s`.
fn of_series(
    p: &Prepared,
    s: &Series,
    own: Option<i64>,
    value: i32,
    at: DateTime<Utc>,
) -> HighlightRef {
    let (wa, wb) = match s.wins {
        Some((a, b)) => (Some(a), Some(b)),
        None => (None, None),
    };
    let (ra, rb) = rounded(ratings(p, s));
    let side = |team, score, rating| RefSide {
        team,
        score,
        won: s.winner == Some(team),
        rating,
        focus: own == Some(team),
    };
    HighlightRef {
        series: s.key.clone(),
        game: None,
        map: None,
        a: side(s.side_a, wa, ra),
        b: side(s.side_b, wb, rb),
        value,
        at,
    }
}

/// O maior atraso em mapas que o vencedor de `s` reverteu (0 sem atraso).
fn deficit(p: &Prepared, s: &Series, winner: i64) -> i32 {
    let (mut won, mut lost, mut worst) = (0, 0, 0);
    for g in p.games_of.get(&s.key).into_iter().flatten() {
        if g.winner == winner {
            won += 1;
        } else {
            lost += 1;
        }
        worst = worst.max(lost - won);
    }
    worst
}

/// Os destaques: os de mapa, de `views`; os de série, de `chosen` (as séries
/// do resumo). Com `mine` (filtro de jogador ou time), a zebra e a virada são
/// só as que ele venceu.
pub fn picks(
    p: &Prepared,
    views: &[View],
    chosen: &[&Series],
    mine: &Option<HashMap<&SeriesKey, i64>>,
) -> Picks {
    let scored: Vec<(&View, i32, i32)> = views
        .iter()
        .filter_map(|v| {
            let (a, b) = v.game.frags?;
            Some((v, i32::from((a - b).abs()), i32::from(a) + i32::from(b)))
        })
        .collect();
    let tie = |v: &View| (v.game.at, v.game.id);
    let biggest_win = scored
        .iter()
        .filter(|(v, ..)| v.side.is_none_or(|t| v.game.winner == t))
        .max_by_key(|(v, margin, _)| (*margin, tie(v)))
        .map(|(v, margin, _)| of_game(p, v, *margin));
    let biggest_loss = scored
        .iter()
        .filter(|(v, ..)| v.side.is_some_and(|t| v.game.winner != t))
        .max_by_key(|(v, margin, _)| (*margin, tie(v)))
        .map(|(v, margin, _)| of_game(p, v, *margin));
    let closest = scored
        .iter()
        .max_by_key(|(v, margin, total)| (-margin, *total, tie(v)))
        .map(|(v, margin, _)| of_game(p, v, *margin));
    let most_frags = scored
        .iter()
        .max_by_key(|(v, _, total)| (*total, tie(v)))
        .map(|(v, _, total)| of_game(p, v, *total));

    let mut upset: Option<(f64, DateTime<Utc>, &Series)> = None;
    let mut comeback: Option<(i32, DateTime<Utc>, &Series)> = None;
    for s in chosen {
        let (Some(winner), Some(last)) = (s.winner, p.games_of.get(&s.key).and_then(|g| g.last()))
        else {
            continue;
        };
        if mine
            .as_ref()
            .is_some_and(|m| m.get(&s.key) != Some(&winner))
        {
            continue;
        }
        let later = |at: DateTime<Utc>, other: &Series| (last.at, &s.key) > (at, &other.key);
        if let Some((a, b)) = ratings(p, s) {
            let (w, l) = if winner == s.side_a { (a, b) } else { (b, a) };
            let gap = l - w;
            if gap > 0.0
                && upset
                    .as_ref()
                    .is_none_or(|(g, at, o)| gap > *g || (gap == *g && later(*at, o)))
            {
                upset = Some((gap, last.at, s));
            }
        }
        let d = deficit(p, s, winner);
        if d > 0
            && comeback
                .as_ref()
                .is_none_or(|(x, at, o)| d > *x || (d == *x && later(*at, o)))
        {
            comeback = Some((d, last.at, s));
        }
    }
    let own = |s: &Series| mine.as_ref().and_then(|m| m.get(&s.key).copied());
    Picks {
        biggest_win,
        biggest_loss,
        closest,
        most_frags,
        upset: upset.map(|(gap, at, s)| of_series(p, s, own(s), gap.round() as i32, at)),
        comeback: comeback.map(|(d, at, s)| of_series(p, s, own(s), d, at)),
    }
}
