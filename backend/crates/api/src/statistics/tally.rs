//! A contagem, pura: dos mapas confirmados, das séries decididas, do
//! histórico do veto, das escalações e do rating antes de cada mapa, tudo o
//! que `Statistics` mostra, sob os filtros combinados (`Filter`).
//!
//! - `veto`: o veto contado pelo que valeu (o `undo` acrescenta uma linha em
//!   vez de apagar o passo, então a pilha é refeita como em `matches::veto`)
//!   e o campeão que jogou cada lugar do draft (o pick, ou a correção da
//!   organização por cima).
//! - `view`: o conjunto de mapas sob os filtros, cada um com o lado da
//!   perspectiva, e as séries do jogador ou time.
//! - `games`: o que é de mapa (mapas, campeões, confrontos, líderes).
//! - `series`: o que é de série (resumo, veto de mapas, draft de campeões,
//!   rating de cada lado).
//! - `highlights`: os destaques, ainda sem os times e o torneio (`report`
//!   junta os nomes).

mod games;
mod highlights;
mod series;
mod veto;
mod view;

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};

use super::types::{ChampionsStatistics, MapsStatistics, Statistics};
use crate::tenants::PersonLabel;

pub use highlights::{HighlightRef, Picks, RefSide};
pub use series::first_games;

/// A série: torneio, fase e chave (sem o prefixo da fase).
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
    /// Frags do lado a e do b; `None` sem placar.
    pub frags: Option<(i16, i16)>,
    pub at: DateTime<Utc>,
}

impl Game {
    /// O outro lado de `team` no mapa.
    fn opponent(&self, team: i64) -> i64 {
        if team == self.side_a {
            self.side_b
        } else {
            self.side_a
        }
    }

    /// Os frags de `team` e os do outro lado.
    fn frags_of(&self, team: i64) -> Option<(i16, i16)> {
        let (a, b) = self.frags?;
        Some(if team == self.side_a { (a, b) } else { (b, a) })
    }
}

/// Uma série decidida.
#[derive(Debug, Clone)]
pub struct Series {
    pub key: SeriesKey,
    pub best_of: i16,
    pub side_a: i64,
    pub side_b: i64,
    /// `None` na série par empatada.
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

/// Um jogador na escalação de um mapa.
#[derive(Debug, Clone, Copy)]
pub struct Appearance {
    pub game: i64,
    pub team: i64,
    pub user: i64,
}

/// O nome de um mapa ou campeão.
#[derive(Debug, Clone)]
pub struct Named {
    pub slug: String,
    pub name: String,
}

/// Os mapas do pool de cada torneio com mapas no site.
pub type Pools = HashMap<i64, Vec<i64>>;

/// O que a contagem lê.
pub struct Input<'a> {
    pub games: &'a [Game],
    pub series: &'a [Series],
    pub veto: &'a [VetoRow],
    pub played: &'a [Played],
    pub lineups: &'a [Appearance],
    pub pools: &'a Pools,
    /// O rating de cada jogador logo antes de cada mapa: (mapa, usuário).
    pub ratings: &'a HashMap<(i64, i64), i32>,
    /// O escopo é de duelo.
    pub duel: bool,
}

/// Os nomes do que aparece na resposta.
pub struct Names<'a> {
    pub maps: &'a HashMap<i64, Named>,
    pub champions: &'a HashMap<i64, Named>,
    pub people: &'a HashMap<i64, PersonLabel>,
}

/// De quem é a perspectiva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Um time do torneio (no duelo, o do jogador).
    Team(i64),
    /// Uma pessoa, pela escalação de cada mapa.
    Person(i64),
}

/// Os filtros, combinados.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filter {
    pub who: Option<Who>,
    pub map: Option<i64>,
    pub champion: Option<i64>,
}

/// O que se lê uma vez e serve a todas as contagens.
struct Prepared<'a> {
    input: &'a Input<'a>,
    /// Os mapas de cada série, por número.
    games_of: HashMap<&'a SeriesKey, Vec<&'a Game>>,
    steps: HashMap<&'a SeriesKey, Vec<veto::Step>>,
    /// O que jogou cada lugar de cada mapa, pelo id do mapa.
    champions: HashMap<i64, Vec<veto::Seat>>,
    /// A escalação de cada mapa: (time, usuário).
    lineup: HashMap<i64, Vec<(i64, i64)>>,
}

impl<'a> Prepared<'a> {
    fn new(input: &'a Input<'a>) -> Self {
        let mut games_of: HashMap<&SeriesKey, Vec<&Game>> = HashMap::new();
        for g in input.games {
            games_of.entry(&g.series).or_default().push(g);
        }
        for games in games_of.values_mut() {
            games.sort_by_key(|g| g.number);
        }
        let steps = veto::steps(input.veto);
        let champions = veto::seats(&steps, &games_of, input.played);
        let mut lineup: HashMap<i64, Vec<(i64, i64)>> = HashMap::new();
        for a in input.lineups {
            lineup.entry(a.game).or_default().push((a.team, a.user));
        }
        Self {
            input,
            games_of,
            steps,
            champions,
            lineup,
        }
    }

    fn seats(&self, game: i64) -> &[veto::Seat] {
        self.champions
            .get(&game)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    fn lineup(&self, game: i64) -> &[(i64, i64)] {
        self.lineup
            .get(&game)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// O time de `who` no mapa `g`, se jogou.
    fn team_in(&self, who: Who, g: &Game) -> Option<i64> {
        match who {
            Who::Team(t) => (g.side_a == t || g.side_b == t).then_some(t),
            Who::Person(u) => self
                .lineup(g.id)
                .iter()
                .find(|(_, user)| *user == u)
                .map(|(team, _)| *team),
        }
    }
}

/// O campeão de `user` (do time `team`) no mapa: o lugar dele no TDM, o do
/// lado no duelo.
fn champion_of(seats: &[veto::Seat], team: i64, user: i64) -> Option<i64> {
    seats
        .iter()
        .find(|s| s.player == Some(user))
        .or_else(|| seats.iter().find(|s| s.player.is_none() && s.team == team))
        .map(|s| s.champion)
}

/// Os mapas, campeões e pessoas que aparecem: os ids para as opções dos
/// filtros.
#[derive(Debug, Default)]
pub struct Present {
    pub maps: HashSet<i64>,
    pub champions: HashSet<i64>,
    pub people: HashSet<i64>,
}

/// O que aparece em tudo o que foi passado (com `who`, só nos mapas e
/// séries dele): arenas jogadas ou vetadas, campeões jogados ou banidos,
/// quem esteve numa escalação.
pub fn present(input: &Input, who: Option<Who>) -> Present {
    let p = Prepared::new(input);
    let mut out = Present::default();
    let mut mine: HashSet<&SeriesKey> = HashSet::new();
    for g in input.games {
        if let Some(w) = who
            && p.team_in(w, g).is_none()
        {
            continue;
        }
        mine.insert(&g.series);
        out.maps.extend(g.map);
        out.champions
            .extend(p.seats(g.id).iter().map(|s| s.champion));
        out.people.extend(p.lineup(g.id).iter().map(|(_, u)| *u));
    }
    if let Some(Who::Team(t)) = who {
        mine.extend(
            input
                .series
                .iter()
                .filter(|s| s.side_a == t || s.side_b == t)
                .map(|s| &s.key),
        );
    }
    for (key, steps) in &p.steps {
        if who.is_some() && !mine.contains(key) {
            continue;
        }
        for s in steps.iter().filter(|s| s.kind != Kind::Vote) {
            out.maps.extend(s.map);
            if s.kind == Kind::Ban {
                out.champions.extend(s.champion);
            }
        }
    }
    out
}

/// Tudo sob `filter`; os destaques saem como referência (`Picks`), para
/// `report` pôr os times e o torneio.
pub fn count(input: &Input, filter: &Filter, names: &Names) -> (Statistics, Picks) {
    let p = Prepared::new(input);
    let views = view::views(&p, filter);
    let mine = view::series_of(&p, filter.who);
    let summary = series::summary(&p, filter, &views, &mine);
    let veto = match filter.champion {
        None => series::map_veto(&p, &mine),
        Some(_) => series::MapVeto::default(),
    };
    let draft = match filter.map {
        None => series::draft(&p, &mine),
        Some(_) => series::Draft::default(),
    };
    let maps = games::maps(&p, &views, veto, names.maps);
    let (champions, matchups) = games::champions(&p, filter, &views, &draft, names.champions);
    let players = match filter.who {
        None => games::players(&p, filter, &views, names.people),
        Some(_) => Vec::new(),
    };
    let picks = highlights::picks(&p, &views, &summary.series_keys, &mine);
    let stats = Statistics {
        duel: input.duel,
        summary: summary.out,
        highlights: Default::default(),
        maps: MapsStatistics {
            veto_series: maps.veto_series,
            first_ban_sides: maps.first_ban_sides,
            side_first_ban_sides: maps.side_first_ban_sides,
            maps: maps.rows,
        },
        champions: ChampionsStatistics {
            draft_series: draft.series,
            first_ban_sides: draft.first_ban_sides,
            side_first_ban_sides: draft.side_first_ban_sides,
            champions,
            matchups,
        },
        players,
    };
    (stats, picks)
}

#[cfg(test)]
mod tests;
