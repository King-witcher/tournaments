//! O conjunto de mapas sob os filtros e as séries do jogador ou time.

use std::collections::HashMap;

use super::{Filter, Game, Prepared, SeriesKey, Who, champion_of};

/// Um mapa do conjunto.
#[derive(Debug, Clone, Copy)]
pub struct View<'a> {
    pub game: &'a Game,
    /// O lado da perspectiva: o do jogador ou time; só com filtro de
    /// campeão, o que o jogou. `None` sem perspectiva, ou no espelho sem
    /// filtro de jogador (os dois lados jogaram o campeão).
    pub side: Option<i64>,
    /// O campeão filtrado jogou dos dois lados.
    pub mirror: bool,
}

impl View<'_> {
    /// O lado da perspectiva, fora o espelho: o que conta nos `side_*`.
    pub fn decided(&self) -> Option<i64> {
        self.side.filter(|_| !self.mirror)
    }

    /// Os lados cujos campeões e jogadores contam: o da perspectiva, ou os
    /// dois.
    pub fn sides(&self) -> Vec<i64> {
        match self.side {
            Some(t) => vec![t],
            None => vec![self.game.side_a, self.game.side_b],
        }
    }
}

/// Os mapas que passam pelos filtros, na ordem de `games`.
pub fn views<'a>(p: &Prepared<'a>, filter: &Filter) -> Vec<View<'a>> {
    let mut out = Vec::new();
    for g in p.input.games {
        if filter.map.is_some() && g.map != filter.map {
            continue;
        }
        let side = match filter.who {
            None => None,
            Some(w) => match p.team_in(w, g) {
                Some(t) => Some(t),
                None => continue,
            },
        };
        let Some(c) = filter.champion else {
            out.push(View {
                game: g,
                side,
                mirror: false,
            });
            continue;
        };
        let seats = p.seats(g.id);
        let has = |team: i64| seats.iter().any(|s| s.team == team && s.champion == c);
        let view = match (filter.who, side) {
            (Some(Who::Person(u)), Some(t)) => {
                (champion_of(seats, t, u) == Some(c)).then(|| View {
                    game: g,
                    side,
                    mirror: has(g.opponent(t)),
                })
            }
            (_, Some(t)) => has(t).then(|| View {
                game: g,
                side,
                mirror: has(g.opponent(t)),
            }),
            (_, None) => match (has(g.side_a), has(g.side_b)) {
                (false, false) => None,
                (a, b) => Some(View {
                    game: g,
                    side: match (a, b) {
                        (true, false) => Some(g.side_a),
                        (false, true) => Some(g.side_b),
                        _ => None,
                    },
                    mirror: a && b,
                }),
            },
        };
        out.extend(view);
    }
    out
}

/// As séries de `who`, com o time dele em cada uma; sem `who`, `None` (todas).
/// O time: as séries dele (pelos lados, W.O. inclusive). A pessoa: as séries
/// em que esteve na escalação de algum mapa (o W.O. não tem escalação).
pub fn series_of<'a>(p: &Prepared<'a>, who: Option<Who>) -> Option<HashMap<&'a SeriesKey, i64>> {
    let who = who?;
    let mut out = HashMap::new();
    match who {
        Who::Team(t) => {
            for s in p.input.series {
                if s.side_a == t || s.side_b == t {
                    out.insert(&s.key, t);
                }
            }
            for g in p.input.games {
                if g.side_a == t || g.side_b == t {
                    out.insert(&g.series, t);
                }
            }
        }
        Who::Person(_) => {
            for g in p.input.games {
                if let Some(t) = p.team_in(who, g) {
                    out.entry(&g.series).or_insert(t);
                }
            }
        }
    }
    Some(out)
}
