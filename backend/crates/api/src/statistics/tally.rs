//! A contagem, pura: dos mapas confirmados, das séries decididas e do
//! histórico do veto, os números de cada mapa e campeão e o resumo. O veto é
//! contado pelo que valeu: o `undo` acrescenta uma linha em vez de apagar o
//! passo, então a pilha é refeita como em `matches::veto` (`last_step`):
//! ban, pick e voto empilham, `undo` desempilha, e o começo do veto e de cada
//! partida fecham o que veio antes. O decisivo não é evento: é o mapa jogado
//! que nenhum lado escolheu, na série de número ímpar com veto de mapas. O
//! pick corrigido pela organização conta pelo campeão que jogou (`correct`).

use std::collections::{BTreeMap, HashMap, HashSet};

use super::types::{
    ChampionStatistics, FocusChampion, FocusMap, FocusStatistics, MapStatistics, ScoreCount,
    Statistics, Summary,
};

/// A série: torneio, fase e chave.
pub type SeriesKey = (i64, i16, String);

/// Um mapa confirmado.
#[derive(Debug, Clone)]
pub struct Game {
    pub id: i64,
    pub series: SeriesKey,
    pub number: i16,
    pub side_a: i64,
    pub side_b: i64,
    pub winner: i64,
    pub map: Option<i64>,
    pub frags: Option<(i16, i16)>,
    /// A melhor de N da série (a gravada no resultado; em andamento, a da fase).
    pub best_of: i16,
}

/// Uma série decidida.
#[derive(Debug, Clone)]
pub struct Series {
    pub key: SeriesKey,
    pub best_of: i16,
    pub winner: Option<i64>,
    /// Mapas de cada lado; `None` no W.O.
    pub wins: Option<(i16, i16)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Begin,
    Game,
    Ban,
    Pick,
    Vote,
    Undo,
}

/// Uma linha do histórico do veto, na ordem do `id`.
#[derive(Debug, Clone)]
pub struct VetoRow {
    pub series: SeriesKey,
    pub kind: Kind,
    /// O time do lado que agiu (`side` já trocado pelo `side_a`/`side_b`).
    pub team: Option<i64>,
    pub map: Option<i64>,
    pub champion: Option<i64>,
    pub pick_game: Option<i16>,
    pub player: Option<i64>,
}

/// O campeão que de fato jogou um lugar do draft, corrigido pela organização
/// (`match_game_champions`).
#[derive(Debug, Clone)]
pub struct Played {
    pub series: SeriesKey,
    pub number: i16,
    /// O time do lado.
    pub team: i64,
    /// Nos times, o jogador; `None` no duelo.
    pub player: Option<i64>,
    pub champion: i64,
}

/// Troca o campeão dos picks que a organização corrigiu pelo que jogou: a
/// contagem lê o pick, e o campeão escolhido é o que jogou.
pub fn correct(veto: &mut [VetoRow], played: &[Played]) {
    if played.is_empty() {
        return;
    }
    for row in veto.iter_mut().filter(|r| r.kind == Kind::Pick) {
        let (Some(_), Some(game), Some(team)) = (row.champion, row.pick_game, row.team) else {
            continue;
        };
        if let Some(p) = played.iter().find(|p| {
            p.series == row.series && p.number == game && p.team == team && p.player == row.player
        }) {
            row.champion = Some(p.champion);
        }
    }
}

/// O nome de um mapa ou campeão.
#[derive(Debug, Clone)]
pub struct Named {
    pub slug: String,
    pub name: String,
}

/// Os mapas do pool de cada torneio com mapas no site.
pub type Pools = HashMap<i64, Vec<i64>>;

/// Um passo do veto que valeu.
#[derive(Debug, Clone)]
struct Step {
    kind: Kind,
    team: i64,
    map: Option<i64>,
    champion: Option<i64>,
    pick_game: Option<i16>,
    player: Option<i64>,
}

/// Os passos que valeram, por série.
fn steps(veto: &[VetoRow]) -> HashMap<&SeriesKey, Vec<Step>> {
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

/// Os mapas confirmados de cada série, por número.
fn by_series(games: &[Game]) -> HashMap<&SeriesKey, Vec<&Game>> {
    let mut out: HashMap<&SeriesKey, Vec<&Game>> = HashMap::new();
    for g in games {
        out.entry(&g.series).or_default().push(g);
    }
    out
}

fn avg(sum: i64, n: i64) -> Option<f64> {
    (n > 0).then(|| (sum as f64 / n as f64 * 10.0).round() / 10.0)
}

#[derive(Default)]
struct MapCount {
    played: i32,
    picked: i32,
    banned: i32,
    deciders: i32,
    veto_series: i32,
    picker_games: i32,
    picker_wins: i32,
    frags: i64,
    margin: i64,
    scored: i64,
}

#[derive(Default)]
struct ChampionCount {
    picked: i32,
    wins: i32,
    banned: i32,
}

/// Mapas, campeões e resumo de tudo o que foi passado.
pub fn overall(
    games: &[Game],
    series: &[Series],
    veto: &[VetoRow],
    pools: &Pools,
    maps: &HashMap<i64, Named>,
    champions: &HashMap<i64, Named>,
) -> Statistics {
    let games_of = by_series(games);
    let steps = steps(veto);
    let mut map_counts: HashMap<i64, MapCount> = HashMap::new();
    let mut champion_counts: HashMap<i64, ChampionCount> = HashMap::new();
    for pool in pools.values() {
        for m in pool {
            map_counts.entry(*m).or_default();
        }
    }

    for g in games {
        let Some(map) = g.map else { continue };
        let c = map_counts.entry(map).or_default();
        c.played += 1;
        if let Some((a, b)) = g.frags {
            c.frags += i64::from(a) + i64::from(b);
            c.margin += i64::from((a - b).abs());
            c.scored += 1;
        }
    }

    let mut map_veto_series = 0;
    let mut champion_draft_series = 0;
    for (key, steps) in &steps {
        let played = games_of.get(key).map(Vec::as_slice).unwrap_or_default();
        let map_steps: Vec<&Step> = steps
            .iter()
            .filter(|s| s.map.is_some() && s.kind != Kind::Vote)
            .collect();
        if !map_steps.is_empty() {
            map_veto_series += 1;
            for m in pools.get(&key.0).map(Vec::as_slice).unwrap_or_default() {
                map_counts.entry(*m).or_default().veto_series += 1;
            }
            let mut picker = HashMap::new();
            for s in &map_steps {
                let map = s.map.unwrap_or_default();
                let c = map_counts.entry(map).or_default();
                if s.kind == Kind::Ban {
                    c.banned += 1;
                } else {
                    c.picked += 1;
                    picker.insert(map, s.team);
                }
            }
            for g in played {
                let Some(map) = g.map else { continue };
                let c = map_counts.entry(map).or_default();
                match picker.get(&map) {
                    Some(team) => {
                        c.picker_games += 1;
                        c.picker_wins += i32::from(g.winner == *team);
                    }
                    None if g.best_of % 2 == 1 => c.deciders += 1,
                    None => {}
                }
            }
        }
        let mut drafted = false;
        for s in steps {
            let Some(champion) = s.champion else { continue };
            drafted = true;
            let c = champion_counts.entry(champion).or_default();
            match s.kind {
                Kind::Ban => c.banned += 1,
                Kind::Pick => {
                    if let Some(g) = played.iter().find(|g| Some(g.number) == s.pick_game) {
                        c.picked += 1;
                        c.wins += i32::from(g.winner == s.team);
                    }
                }
                _ => {}
            }
        }
        champion_draft_series += i32::from(drafted);
    }

    let mut maps_out: Vec<MapStatistics> = map_counts
        .into_iter()
        .filter_map(|(id, c)| {
            let named = maps.get(&id)?;
            Some(MapStatistics {
                slug: named.slug.clone(),
                name: named.name.clone(),
                played: c.played,
                picked: c.picked,
                banned: c.banned,
                deciders: c.deciders,
                veto_series: c.veto_series,
                picker_games: c.picker_games,
                picker_wins: c.picker_wins,
                avg_frags: avg(c.frags, c.scored),
                avg_margin: avg(c.margin, c.scored),
            })
        })
        .collect();
    maps_out.sort_by(|a, b| {
        (b.played, b.banned)
            .cmp(&(a.played, a.banned))
            .then_with(|| a.name.cmp(&b.name))
    });
    let mut champions_out: Vec<ChampionStatistics> = champion_counts
        .into_iter()
        .filter(|(_, c)| c.picked > 0 || c.banned > 0)
        .filter_map(|(id, c)| {
            let named = champions.get(&id)?;
            Some(ChampionStatistics {
                slug: named.slug.clone(),
                name: named.name.clone(),
                picked: c.picked,
                wins: c.wins,
                banned: c.banned,
            })
        })
        .collect();
    champions_out.sort_by(|a, b| {
        (b.picked, b.banned)
            .cmp(&(a.picked, a.banned))
            .then_with(|| a.name.cmp(&b.name))
    });

    Statistics {
        summary: Summary {
            map_veto_series,
            champion_draft_series,
            ..summary(games, series, &games_of)
        },
        maps: maps_out,
        champions: champions_out,
    }
}

/// O resumo das séries e dos mapas (sem o veto).
fn summary(
    games: &[Game],
    series: &[Series],
    games_of: &HashMap<&SeriesKey, Vec<&Game>>,
) -> Summary {
    let mut out = Summary {
        series: series.len() as i32,
        games: games.len() as i32,
        ..Summary::default()
    };
    let mut scores: BTreeMap<(i16, i16), i32> = BTreeMap::new();
    for s in series {
        let Some((a, b)) = s.wins else {
            out.walkovers += i32::from(s.winner.is_some());
            continue;
        };
        if s.best_of >= 2 {
            *scores.entry((a.max(b), a.min(b))).or_default() += 1;
        }
        if s.best_of >= 3 && s.best_of % 2 == 1 {
            out.full_length.of += 1;
            out.full_length.count += i32::from(a + b == s.best_of);
        }
        let first = games_of
            .get(&s.key)
            .and_then(|gs| gs.iter().find(|g| g.number == 1));
        if let (true, Some(winner), Some(first)) = (s.best_of >= 3, s.winner, first) {
            out.comebacks.of += 1;
            out.comebacks.count += i32::from(first.winner != winner);
        }
    }
    let mut scores: Vec<ScoreCount> = scores
        .into_iter()
        .map(|((winner, loser), count)| ScoreCount {
            winner,
            loser,
            count,
        })
        .collect();
    scores.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then((b.winner + b.loser).cmp(&(a.winner + a.loser)))
            .then(b.winner.cmp(&a.winner))
    });
    out.scores = scores;
    out
}

/// De quem são as estatísticas detalhadas.
pub enum Focus {
    /// Um time do torneio: os mapas e passos do lado dele.
    Team(i64),
    /// Uma pessoa: os mapas em que estava na escalação (`lineup`: mapa →
    /// time dela nele) e os passos do lado dela nessas séries; o pick de
    /// campeão, só o dela (no duelo, sem jogador no evento, o do lado).
    Person {
        user: i64,
        lineup: HashMap<i64, i64>,
    },
}

impl Focus {
    /// O time dele no mapa `g`, se jogou.
    fn team_in(&self, g: &Game) -> Option<i64> {
        match self {
            Self::Team(t) => (g.side_a == *t || g.side_b == *t).then_some(*t),
            Self::Person { lineup, .. } => lineup.get(&g.id).copied(),
        }
    }
}

#[derive(Default)]
struct FocusCount {
    played: i32,
    wins: i32,
    picked: i32,
    banned: i32,
    banned_against: i32,
}

/// Mapas e campeões de `focus`. `sides` são os dois times de cada série (do
/// histórico do veto ou dos mapas), para achar as séries de um time.
pub fn focused(
    focus: &Focus,
    games: &[Game],
    veto: &[VetoRow],
    sides: &HashMap<SeriesKey, (i64, i64)>,
    maps: &HashMap<i64, Named>,
    champions: &HashMap<i64, Named>,
) -> FocusStatistics {
    let games_of = by_series(games);
    let mut map_counts: HashMap<i64, FocusCount> = HashMap::new();
    let mut champion_counts: HashMap<i64, FocusCount> = HashMap::new();
    // O time dele em cada série que jogou.
    let mut series_team: HashMap<&SeriesKey, i64> = HashMap::new();
    let mut played_games: HashSet<i64> = HashSet::new();
    for g in games {
        let Some(team) = focus.team_in(g) else {
            continue;
        };
        series_team.insert(&g.series, team);
        played_games.insert(g.id);
        let Some(map) = g.map else { continue };
        let c = map_counts.entry(map).or_default();
        c.played += 1;
        c.wins += i32::from(g.winner == team);
    }
    if let Focus::Team(t) = focus {
        for (key, (a, b)) in sides {
            if a == t || b == t {
                series_team.insert(key, *t);
            }
        }
    }

    for (key, steps) in steps(veto) {
        let Some(&team) = series_team.get(key) else {
            continue;
        };
        let played = games_of.get(key).map(Vec::as_slice).unwrap_or_default();
        for s in steps {
            let mine = s.team == team;
            if let Some(map) = s.map {
                let c = map_counts.entry(map).or_default();
                match (s.kind, mine) {
                    (Kind::Ban, true) => c.banned += 1,
                    (Kind::Ban, false) => c.banned_against += 1,
                    (Kind::Pick, true) => c.picked += 1,
                    _ => {}
                }
            } else if let Some(champion) = s.champion {
                let c = champion_counts.entry(champion).or_default();
                match (s.kind, mine) {
                    (Kind::Ban, true) => c.banned += 1,
                    (Kind::Ban, false) => c.banned_against += 1,
                    (Kind::Pick, true) => {
                        let Some(g) = played.iter().find(|g| Some(g.number) == s.pick_game) else {
                            continue;
                        };
                        let counts = match focus {
                            Focus::Team(_) => true,
                            Focus::Person { user, .. } => match s.player {
                                Some(p) => p == *user,
                                None => played_games.contains(&g.id),
                            },
                        };
                        if counts {
                            c.picked += 1;
                            c.wins += i32::from(g.winner == team);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let mut out_maps: Vec<FocusMap> = map_counts
        .into_iter()
        .filter_map(|(id, c)| {
            let named = maps.get(&id)?;
            Some(FocusMap {
                slug: named.slug.clone(),
                name: named.name.clone(),
                played: c.played,
                wins: c.wins,
                picked: c.picked,
                banned: c.banned,
                banned_against: c.banned_against,
            })
        })
        .collect();
    out_maps.sort_by(|a, b| {
        (b.played, b.picked, b.banned)
            .cmp(&(a.played, a.picked, a.banned))
            .then_with(|| a.name.cmp(&b.name))
    });
    let mut out_champions: Vec<FocusChampion> = champion_counts
        .into_iter()
        .filter(|(_, c)| c.picked > 0 || c.banned > 0 || c.banned_against > 0)
        .filter_map(|(id, c)| {
            let named = champions.get(&id)?;
            Some(FocusChampion {
                slug: named.slug.clone(),
                name: named.name.clone(),
                picked: c.picked,
                wins: c.wins,
                banned: c.banned,
                banned_against: c.banned_against,
            })
        })
        .collect();
    out_champions.sort_by(|a, b| {
        (b.picked, b.banned)
            .cmp(&(a.picked, a.banned))
            .then_with(|| a.name.cmp(&b.name))
    });
    FocusStatistics {
        maps: out_maps,
        champions: out_champions,
    }
}

#[cfg(test)]
mod tests;
