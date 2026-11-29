//! O veto que valeu e o campeão que jogou cada lugar.

use std::collections::HashMap;

use super::{Game, Kind, Played, SeriesKey, VetoRow};

/// Um passo do veto que valeu.
#[derive(Debug, Clone)]
pub struct Step {
    pub kind: Kind,
    pub team: i64,
    pub map: Option<i64>,
    pub champion: Option<i64>,
    pub pick_game: Option<i16>,
    pub player: Option<i64>,
}

impl Step {
    /// Ban ou pick de mapa (o voto não é veto de mapas).
    pub fn of_map(&self) -> Option<i64> {
        self.map
            .filter(|_| matches!(self.kind, Kind::Ban | Kind::Pick))
    }

    /// Ban ou pick de campeão.
    pub fn of_champion(&self) -> Option<i64> {
        self.champion
            .filter(|_| matches!(self.kind, Kind::Ban | Kind::Pick))
    }
}

/// Os passos que valeram, por série: ban, pick e voto empilham, `undo`
/// desempilha, e o começo do veto e de cada partida fecham o que veio antes
/// (como `last_step` em `matches::veto`).
pub fn steps(veto: &[VetoRow]) -> HashMap<&SeriesKey, Vec<Step>> {
    let mut out: HashMap<&SeriesKey, (Vec<Step>, usize)> = HashMap::new();
    for row in veto {
        let (steps, floor) = out.entry(&row.series).or_default();
        match row.kind {
            Kind::Begin | Kind::Game => *floor = steps.len(),
            Kind::Undo => {
                if steps.len() > *floor {
                    steps.pop();
                }
            }
            // O passo sem lado não acontece (o sorteio grava o lado da vez);
            // fica fora, mas ocupa o lugar na pilha do desfazer.
            Kind::Ban | Kind::Pick | Kind::Vote => steps.push(Step {
                kind: row.kind,
                team: row.team.unwrap_or(0),
                map: row.map,
                champion: row.champion,
                pick_game: row.pick_game,
                player: row.player,
            }),
        }
    }
    out.into_iter()
        .map(|(k, (s, _))| (k, s.into_iter().filter(|s| s.team != 0).collect()))
        .collect()
}

/// Um lugar do draft num mapa jogado e o campeão que o jogou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub team: i64,
    /// Nos times, o jogador; `None` no duelo.
    pub player: Option<i64>,
    pub champion: i64,
}

/// O que jogou cada lugar de cada mapa jogado, pelo id do mapa: o pick do
/// draft para aquele mapa, com a correção da organização por cima (e a
/// correção de um lugar sem pick também conta).
pub fn seats(
    steps: &HashMap<&SeriesKey, Vec<Step>>,
    games_of: &HashMap<&SeriesKey, Vec<&Game>>,
    played: &[Played],
) -> HashMap<i64, Vec<Seat>> {
    let game_id = |series: &SeriesKey, number: i16| {
        games_of
            .get(series)?
            .iter()
            .find(|g| g.number == number)
            .map(|g| g.id)
    };
    let mut out: HashMap<i64, Vec<Seat>> = HashMap::new();
    for (series, steps) in steps {
        for s in steps.iter().filter(|s| s.kind == Kind::Pick) {
            let (Some(champion), Some(number)) = (s.champion, s.pick_game) else {
                continue;
            };
            let Some(game) = game_id(series, number) else {
                continue;
            };
            out.entry(game).or_default().push(Seat {
                team: s.team,
                player: s.player,
                champion,
            });
        }
    }
    for p in played {
        let Some(game) = game_id(&p.series, p.number) else {
            continue;
        };
        let seats = out.entry(game).or_default();
        match seats
            .iter_mut()
            .find(|s| s.team == p.team && s.player == p.player)
        {
            Some(seat) => seat.champion = p.champion,
            None => seats.push(Seat {
                team: p.team,
                player: p.player,
                champion: p.champion,
            }),
        }
    }
    out
}
