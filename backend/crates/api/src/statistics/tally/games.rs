//! O que é de mapa: as linhas de mapas e de campeões (com o veto e o draft
//! das séries ao lado), os confrontos de campeões e os líderes.

use std::collections::{HashMap, HashSet};

use super::{
    Filter, Kind, Named, Prepared, Who, champion_of,
    series::{Draft, MapVeto},
    veto::Seat,
    view::View,
};
use crate::{
    statistics::types::{ChampionStatistics, MapStatistics, Matchup, PlayerStatistics},
    tenants::PersonLabel,
};

#[derive(Default)]
struct MapGames {
    played: i32,
    side_games: i32,
    side_wins: i32,
    picker_games: i32,
    picker_wins: i32,
    scored: i32,
    frags: i32,
    margin: i32,
    side_scored: i32,
    side_frags: i32,
    side_frags_against: i32,
}

pub struct MapsOut {
    pub veto_series: i32,
    pub first_ban_sides: i32,
    pub side_first_ban_sides: i32,
    pub rows: Vec<MapStatistics>,
}

/// Os mapas: os números dos mapas do conjunto e o veto das séries.
pub fn maps(p: &Prepared, views: &[View], veto: MapVeto, names: &HashMap<i64, Named>) -> MapsOut {
    let mut counts: HashMap<i64, MapGames> = HashMap::new();
    for v in views {
        let g = v.game;
        let Some(map) = g.map else { continue };
        let c = counts.entry(map).or_default();
        c.played += 1;
        let side = v.decided();
        if let Some(t) = side {
            c.side_games += 1;
            c.side_wins += i32::from(g.winner == t);
        }
        let picker = p.steps.get(&g.series).and_then(|steps| {
            steps
                .iter()
                .find(|s| s.kind == Kind::Pick && s.map == Some(map))
                .map(|s| s.team)
        });
        if let Some(t) = picker {
            c.picker_games += 1;
            c.picker_wins += i32::from(g.winner == t);
        }
        if let Some((a, b)) = g.frags {
            c.scored += 1;
            c.frags += i32::from(a) + i32::from(b);
            c.margin += i32::from((a - b).abs());
        }
        if let Some((own, other)) = side.and_then(|t| g.frags_of(t)) {
            c.side_scored += 1;
            c.side_frags += i32::from(own);
            c.side_frags_against += i32::from(other);
        }
    }
    let ids: HashSet<i64> = counts.keys().chain(veto.rows.keys()).copied().collect();
    let mut rows: Vec<MapStatistics> = ids
        .into_iter()
        .filter_map(|id| {
            let named = names.get(&id)?;
            let c = counts.remove(&id).unwrap_or_default();
            let x = veto.rows.get(&id).copied().unwrap_or_default();
            Some(MapStatistics {
                slug: named.slug.clone(),
                name: named.name.clone(),
                played: c.played,
                side_games: c.side_games,
                side_wins: c.side_wins,
                picker_games: c.picker_games,
                picker_wins: c.picker_wins,
                scored: c.scored,
                frags: c.frags,
                margin: c.margin,
                side_scored: c.side_scored,
                side_frags: c.side_frags,
                side_frags_against: c.side_frags_against,
                veto_series: x.veto_series,
                banned: x.banned,
                picked: x.picked,
                deciders: x.deciders,
                leftover: x.leftover,
                side_banned: x.side_banned,
                side_picked: x.side_picked,
                first_bans: x.first_bans,
                side_first_bans: x.side_first_bans,
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        (b.played, b.veto_series)
            .cmp(&(a.played, a.veto_series))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.slug.cmp(&b.slug))
    });
    MapsOut {
        veto_series: veto.series,
        first_ban_sides: veto.first_ban_sides,
        side_first_ban_sides: veto.side_first_ban_sides,
        rows,
    }
}

/// Os lugares do mapa `v` que contam: o do jogador filtrado, ou os dos
/// lados da perspectiva.
fn counted(p: &Prepared, filter: &Filter, v: &View) -> Vec<Seat> {
    let seats = p.seats(v.game.id);
    match (filter.who, v.side) {
        (Some(Who::Person(u)), Some(t)) => champion_of(seats, t, u)
            .map(|champion| Seat {
                team: t,
                player: Some(u),
                champion,
            })
            .into_iter()
            .collect(),
        _ => {
            let sides = v.sides();
            seats
                .iter()
                .filter(|s| sides.contains(&s.team))
                .copied()
                .collect()
        }
    }
}

/// O mesmo campeão do outro lado do mapa.
fn mirrored(seats: &[Seat], opponent: i64, champion: i64) -> bool {
    seats
        .iter()
        .any(|s| s.team == opponent && s.champion == champion)
}

#[derive(Default)]
struct ChampionGames {
    picked: i32,
    decided: i32,
    wins: i32,
}

/// Os campeões (os mapas do conjunto e o draft das séries) e, no duelo com
/// filtro de campeão, os confrontos dele.
pub fn champions(
    p: &Prepared,
    filter: &Filter,
    views: &[View],
    draft: &Draft,
    names: &HashMap<i64, Named>,
) -> (Vec<ChampionStatistics>, Vec<Matchup>) {
    let mut counts: HashMap<i64, ChampionGames> = HashMap::new();
    let mut matchups: HashMap<i64, (i32, i32)> = HashMap::new();
    for v in views {
        let g = v.game;
        let seats = p.seats(g.id);
        for s in counted(p, filter, v) {
            let c = counts.entry(s.champion).or_default();
            c.picked += 1;
            if !mirrored(seats, g.opponent(s.team), s.champion) {
                c.decided += 1;
                c.wins += i32::from(g.winner == s.team);
            }
        }
        let (true, Some(champion), Some(t)) = (p.input.duel, filter.champion, v.decided()) else {
            continue;
        };
        let opponent = g.opponent(t);
        if let Some(o) = seats
            .iter()
            .find(|s| s.team == opponent && s.champion != champion)
        {
            let m = matchups.entry(o.champion).or_default();
            if g.winner == t {
                m.0 += 1;
            } else {
                m.1 += 1;
            }
        }
    }
    let ids: HashSet<i64> = counts.keys().chain(draft.rows.keys()).copied().collect();
    let mut rows: Vec<ChampionStatistics> = ids
        .into_iter()
        .filter_map(|id| {
            let named = names.get(&id)?;
            let c = counts.remove(&id).unwrap_or_default();
            let d = draft.rows.get(&id).copied().unwrap_or_default();
            Some(ChampionStatistics {
                slug: named.slug.clone(),
                name: named.name.clone(),
                picked: c.picked,
                decided: c.decided,
                wins: c.wins,
                presence: d.presence,
                banned: d.banned,
                side_banned: d.side_banned,
                first_bans: d.first_bans,
                side_first_bans: d.side_first_bans,
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        (b.picked, b.presence, b.banned)
            .cmp(&(a.picked, a.presence, a.banned))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.slug.cmp(&b.slug))
    });
    let mut matchups: Vec<Matchup> = matchups
        .into_iter()
        .filter_map(|(id, (wins, losses))| {
            let named = names.get(&id)?;
            Some(Matchup {
                slug: named.slug.clone(),
                name: named.name.clone(),
                wins,
                losses,
            })
        })
        .collect();
    matchups.sort_by(|a, b| {
        (b.wins + b.losses, b.wins)
            .cmp(&(a.wins + a.losses, a.wins))
            .then_with(|| a.name.cmp(&b.name))
    });
    (rows, matchups)
}

#[derive(Default)]
struct PlayerGames {
    games: i32,
    decided: i32,
    wins: i32,
    scored: i32,
    frags: i32,
    frags_against: i32,
    champions: HashSet<i64>,
}

/// Os jogadores dos mapas do conjunto (dos lados da perspectiva; com filtro
/// de campeão, só quem o jogou).
pub fn players(
    p: &Prepared,
    filter: &Filter,
    views: &[View],
    people: &HashMap<i64, PersonLabel>,
) -> Vec<PlayerStatistics> {
    let mut counts: HashMap<i64, PlayerGames> = HashMap::new();
    for v in views {
        let g = v.game;
        let seats = p.seats(g.id);
        let sides = v.sides();
        for &(team, user) in p.lineup(g.id) {
            if !sides.contains(&team) {
                continue;
            }
            let champion = champion_of(seats, team, user);
            if filter.champion.is_some() && champion != filter.champion {
                continue;
            }
            let mirror = filter
                .champion
                .is_some_and(|c| mirrored(seats, g.opponent(team), c));
            let c = counts.entry(user).or_default();
            c.games += 1;
            if !mirror {
                c.decided += 1;
                c.wins += i32::from(g.winner == team);
            }
            if let (true, Some((own, other))) = (p.input.duel, g.frags_of(team)) {
                c.scored += 1;
                c.frags += i32::from(own);
                c.frags_against += i32::from(other);
            }
            c.champions.extend(champion);
        }
    }
    let mut rows: Vec<PlayerStatistics> = counts
        .into_iter()
        .filter_map(|(user, c)| {
            Some(PlayerStatistics {
                player: people.get(&user)?.clone(),
                games: c.games,
                decided: c.decided,
                wins: c.wins,
                scored: c.scored,
                frags: c.frags,
                frags_against: c.frags_against,
                champions: c.champions.len() as i32,
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        (b.games, b.wins)
            .cmp(&(a.games, a.wins))
            .then_with(|| {
                a.player
                    .nickname
                    .to_lowercase()
                    .cmp(&b.player.nickname.to_lowercase())
            })
            .then(a.player.user_id.cmp(&b.player.user_id))
    });
    rows
}
