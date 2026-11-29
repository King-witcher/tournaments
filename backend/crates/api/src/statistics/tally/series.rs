//! O que é de série: o resumo, o veto de mapas, o draft de campeões e o
//! rating de cada lado antes do mapa 1.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::{Filter, Game, Kind, Prepared, Series, SeriesKey, view::View};
use crate::statistics::types::{Record, ScoreCount, SideScore, Summary};

/// O mapa de menor número de cada série: o rating de antes dele é o da série.
pub fn first_games(games: &[Game]) -> Vec<i64> {
    let mut first: HashMap<&SeriesKey, &Game> = HashMap::new();
    for g in games {
        let e = first.entry(&g.series).or_insert(g);
        if g.number < e.number {
            *e = g;
        }
    }
    first.into_values().map(|g| g.id).collect()
}

/// O rating de cada lado da série antes do mapa 1: a média do de cada
/// jogador da escalação; `None` se algum jogador não tem (o torneio não
/// conta para o rating) ou se a série não tem mapa.
pub fn ratings(p: &Prepared, s: &Series) -> Option<(f64, f64)> {
    let first = p.games_of.get(&s.key)?.first()?;
    let lineup = p.lineup(first.id);
    let side = |team: i64| -> Option<f64> {
        let mut sum = 0.0;
        let mut n = 0.0;
        for (_, user) in lineup.iter().filter(|(t, _)| *t == team) {
            sum += f64::from(*p.input.ratings.get(&(first.id, *user))?);
            n += 1.0;
        }
        (n > 0.0).then(|| sum / n)
    };
    Some((side(s.side_a)?, side(s.side_b)?))
}

/// O resumo e as séries que entraram nele.
pub struct SummaryOut<'a> {
    pub out: Summary,
    pub series_keys: Vec<&'a Series>,
}

/// As séries do resumo: as decididas do escopo (as de `mine`, se houver),
/// e, com filtro de mapa ou campeão, só as que têm mapa do conjunto.
pub fn summary<'a>(
    p: &Prepared<'a>,
    filter: &Filter,
    views: &[View],
    mine: &Option<HashMap<&'a SeriesKey, i64>>,
) -> SummaryOut<'a> {
    let narrowed = filter.map.is_some() || filter.champion.is_some();
    let with_view: HashSet<&SeriesKey> = views.iter().map(|v| &v.game.series).collect();
    let chosen: Vec<&Series> = p
        .input
        .series
        .iter()
        .filter(|s| mine.as_ref().is_none_or(|m| m.contains_key(&s.key)))
        .filter(|s| !narrowed || with_view.contains(&s.key))
        .collect();

    let mut out = Summary {
        series: chosen.len() as i32,
        games: views.len() as i32,
        ..Summary::default()
    };
    let mut scores: BTreeMap<(i16, i16), i32> = BTreeMap::new();
    for s in &chosen {
        if let (Some(winner), Some((a, b))) = (s.winner, ratings(p, s))
            && a != b
        {
            out.favorite_wins.of += 1;
            let favorite = if a > b { s.side_a } else { s.side_b };
            out.favorite_wins.count += i32::from(winner == favorite);
        }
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
        let first = p
            .games_of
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
    out.record = mine.as_ref().map(|m| record(m, &chosen, views));
    SummaryOut {
        out,
        series_keys: chosen,
    }
}

/// A campanha do jogador ou time nas séries `chosen` e nos mapas `views`.
fn record(mine: &HashMap<&SeriesKey, i64>, chosen: &[&Series], views: &[View]) -> Record {
    let mut out = Record::default();
    let mut scores: BTreeMap<(i16, i16), i32> = BTreeMap::new();
    for s in chosen {
        let Some(&own) = mine.get(&s.key) else {
            continue;
        };
        match s.winner {
            Some(w) if w == own => out.series_won += 1,
            Some(_) => out.series_lost += 1,
            None => out.series_drawn += 1,
        }
        if let (Some((a, b)), true) = (s.wins, s.best_of >= 2) {
            let score = if own == s.side_a { (a, b) } else { (b, a) };
            *scores.entry(score).or_default() += 1;
        }
    }
    for v in views {
        if let Some(t) = v.decided() {
            if v.game.winner == t {
                out.games_won += 1;
            } else {
                out.games_lost += 1;
            }
        }
    }
    let mut scores: Vec<SideScore> = scores
        .into_iter()
        .map(|((won, lost), count)| SideScore { won, lost, count })
        .collect();
    scores.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then((b.won + b.lost).cmp(&(a.won + a.lost)))
            .then(b.won.cmp(&a.won))
    });
    out.scores = scores;
    out
}

/// As séries do veto e do draft: decididas nos mapas (sem W.O.), as de
/// `mine` se houver, com o time dele em cada uma.
fn vetoed<'a>(
    p: &Prepared<'a>,
    mine: &Option<HashMap<&'a SeriesKey, i64>>,
) -> Vec<(&'a Series, Option<i64>)> {
    p.input
        .series
        .iter()
        .filter(|s| s.wins.is_some())
        .filter_map(|s| match mine {
            None => Some((s, None)),
            Some(m) => m.get(&s.key).map(|t| (s, Some(*t))),
        })
        .collect()
}

/// Um mapa no veto das séries.
#[derive(Debug, Default, Clone, Copy)]
pub struct MapVetoRow {
    pub veto_series: i32,
    pub banned: i32,
    pub picked: i32,
    pub deciders: i32,
    pub leftover: i32,
    pub side_banned: i32,
    pub side_picked: i32,
    pub first_bans: i32,
    pub side_first_bans: i32,
}

#[derive(Debug, Default)]
pub struct MapVeto {
    pub series: i32,
    pub first_ban_sides: i32,
    pub side_first_ban_sides: i32,
    pub rows: HashMap<i64, MapVetoRow>,
}

/// O veto de mapas: para cada série com veto, cada mapa do pool (com os que
/// o veto ou a série tiveram fora dele) cai numa categoria só, nesta ordem:
/// escolhido, jogado sem escolha (decisivo), banido, sobrou.
pub fn map_veto<'a>(p: &Prepared<'a>, mine: &Option<HashMap<&'a SeriesKey, i64>>) -> MapVeto {
    let mut out = MapVeto::default();
    for (s, own) in vetoed(p, mine) {
        let steps: Vec<_> = p
            .steps
            .get(&s.key)
            .map(|st| st.iter().filter(|x| x.of_map().is_some()).collect())
            .unwrap_or_default();
        if steps.is_empty() {
            continue;
        }
        out.series += 1;
        let mut picked: HashMap<i64, i64> = HashMap::new();
        let mut banned: HashMap<i64, i64> = HashMap::new();
        let mut first: BTreeMap<i64, i64> = BTreeMap::new();
        for st in &steps {
            let map = st.map.unwrap_or_default();
            if st.kind == Kind::Pick {
                picked.entry(map).or_insert(st.team);
            } else {
                banned.entry(map).or_insert(st.team);
                first.entry(st.team).or_insert(map);
            }
        }
        let played: HashSet<i64> = p
            .games_of
            .get(&s.key)
            .map(|gs| gs.iter().filter_map(|g| g.map).collect())
            .unwrap_or_default();
        let pool: BTreeSet<i64> = p
            .input
            .pools
            .get(&s.key.0)
            .into_iter()
            .flatten()
            .copied()
            .chain(picked.keys().copied())
            .chain(banned.keys().copied())
            .chain(played.iter().copied())
            .collect();
        for m in pool {
            let row = out.rows.entry(m).or_default();
            row.veto_series += 1;
            if let Some(team) = picked.get(&m) {
                row.picked += 1;
                row.side_picked += i32::from(Some(*team) == own);
            } else if played.contains(&m) {
                row.deciders += 1;
            } else if let Some(team) = banned.get(&m) {
                row.banned += 1;
                row.side_banned += i32::from(Some(*team) == own);
            } else {
                row.leftover += 1;
            }
        }
        for (team, map) in first {
            let row = out.rows.entry(map).or_default();
            let mine = Some(team) == own;
            row.first_bans += 1;
            row.side_first_bans += i32::from(mine);
            out.first_ban_sides += 1;
            out.side_first_ban_sides += i32::from(mine);
        }
    }
    out
}

/// Um campeão no draft das séries.
#[derive(Debug, Default, Clone, Copy)]
pub struct DraftRow {
    pub presence: i32,
    pub banned: i32,
    pub side_banned: i32,
    pub first_bans: i32,
    pub side_first_bans: i32,
}

#[derive(Debug, Default)]
pub struct Draft {
    pub series: i32,
    pub first_ban_sides: i32,
    pub side_first_ban_sides: i32,
    pub rows: HashMap<i64, DraftRow>,
}

/// O draft de campeões: bans (o primeiro de cada lado à parte) e presença
/// (jogado num mapa da série ou banido nela).
pub fn draft<'a>(p: &Prepared<'a>, mine: &Option<HashMap<&'a SeriesKey, i64>>) -> Draft {
    let mut out = Draft::default();
    for (s, own) in vetoed(p, mine) {
        let steps: Vec<_> = p
            .steps
            .get(&s.key)
            .map(|st| st.iter().filter(|x| x.of_champion().is_some()).collect())
            .unwrap_or_default();
        if steps.is_empty() {
            continue;
        }
        out.series += 1;
        let mut present: HashSet<i64> = HashSet::new();
        let mut first: BTreeMap<i64, i64> = BTreeMap::new();
        for st in steps.iter().filter(|x| x.kind == Kind::Ban) {
            let champion = st.champion.unwrap_or_default();
            let row = out.rows.entry(champion).or_default();
            row.banned += 1;
            row.side_banned += i32::from(Some(st.team) == own);
            present.insert(champion);
            first.entry(st.team).or_insert(champion);
        }
        for g in p.games_of.get(&s.key).into_iter().flatten() {
            present.extend(p.seats(g.id).iter().map(|x| x.champion));
        }
        for c in present {
            out.rows.entry(c).or_default().presence += 1;
        }
        for (team, champion) in first {
            let row = out.rows.entry(champion).or_default();
            let mine = Some(team) == own;
            row.first_bans += 1;
            row.side_first_bans += i32::from(mine);
            out.first_ban_sides += 1;
            out.side_first_ban_sides += i32::from(mine);
        }
    }
    out
}
