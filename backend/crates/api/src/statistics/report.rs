//! Monta cada resposta: lê (`db`, o rating antes de cada série, os nomes),
//! acha os filtros que valem no escopo, conta (`tally`) e põe os times e o
//! torneio nos destaques.

use std::collections::{HashMap, HashSet};

use sqlx::{PgConnection, PgPool};

use super::{
    db::{self, Loaded},
    tally::{self, Filter, HighlightRef, Input, Named, Names, Picks, Present, RefSide, Who},
    types::{
        Highlight, HighlightSide, Highlights, MemberFilters, MemberOptions, MemberStatistics,
        Statistics, StatisticsLabel, TenantFilters, TenantOptions, TenantStatistics,
        TournamentFilters, TournamentOptions, TournamentStatistics,
    },
};
use crate::{
    matches::MatchKey,
    ratings,
    shared::ApiError,
    teams::{self, Team},
    tenants::{self, PersonLabel, TenantId},
    tournaments::StoredTournament,
};

/// A modalidade pedida, se existe; senão, a de mais mapas (no empate, a menor).
fn chosen(sizes: &[(i16, i64)], asked: Option<i16>) -> Option<i16> {
    asked
        .filter(|a| sizes.iter().any(|(s, _)| s == a))
        .or_else(|| {
            sizes
                .iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
                .map(|(s, _)| *s)
        })
}

/// O que se lê de um escopo para contar.
struct Read {
    loaded: Loaded,
    ratings: HashMap<(i64, i64), i32>,
    maps: HashMap<i64, Named>,
    champions: HashMap<i64, Named>,
}

impl Read {
    async fn new(
        db: &PgPool,
        conn: &mut PgConnection,
        tenant: TenantId,
        tournaments: &[i64],
        stage: Option<i16>,
    ) -> Result<Self, ApiError> {
        let loaded = db::load(db, tournaments, stage).await?;
        let ratings =
            ratings::before_games(conn, tenant, &tally::first_games(&loaded.games)).await?;
        let (maps, champions) = db::names(db).await?;
        Ok(Self {
            loaded,
            ratings,
            maps,
            champions,
        })
    }

    fn input(&self, duel: bool) -> Input<'_> {
        Input {
            games: &self.loaded.games,
            series: &self.loaded.series,
            veto: &self.loaded.veto,
            played: &self.loaded.played,
            lineups: &self.loaded.lineups,
            pools: &self.loaded.pools,
            ratings: &self.ratings,
            duel,
        }
    }

    /// As opções de mapa e campeão do que aparece, por nome.
    fn options(&self, present: &Present) -> (Vec<StatisticsLabel>, Vec<StatisticsLabel>) {
        (
            labels(&self.maps, &present.maps),
            labels(&self.champions, &present.champions),
        )
    }

    /// O id do slug pedido entre os que aparecem; `None` (filtro ignorado)
    /// se não aparece.
    fn find(names: &HashMap<i64, Named>, ids: &HashSet<i64>, slug: Option<&str>) -> Option<i64> {
        let slug = slug?;
        ids.iter()
            .copied()
            .find(|id| names.get(id).is_some_and(|n| n.slug == slug))
    }

    /// Conta sob `filter` e põe os nomes nos destaques.
    async fn count(
        &self,
        db: &PgPool,
        conn: &mut PgConnection,
        tenant: TenantId,
        duel: bool,
        filter: &Filter,
        people: &HashMap<i64, PersonLabel>,
    ) -> Result<Statistics, ApiError> {
        let input = self.input(duel);
        let names = Names {
            maps: &self.maps,
            champions: &self.champions,
            people,
        };
        let (mut stats, picks) = tally::count(&input, filter, &names);
        stats.highlights = highlights(db, conn, tenant, &picks, &self.maps).await?;
        Ok(stats)
    }
}

fn labels(names: &HashMap<i64, Named>, ids: &HashSet<i64>) -> Vec<StatisticsLabel> {
    let mut out: Vec<StatisticsLabel> = ids
        .iter()
        .filter_map(|id| names.get(id))
        .map(|n| StatisticsLabel {
            slug: n.slug.clone(),
            name: n.name.clone(),
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.slug.cmp(&b.slug)));
    out
}

/// Os destaques com os times (`teams::by_ids`) e o torneio de cada um; o que
/// não acha o time ou o torneio fica de fora.
async fn highlights(
    db: &PgPool,
    conn: &mut PgConnection,
    tenant: TenantId,
    picks: &Picks,
    maps: &HashMap<i64, Named>,
) -> Result<Highlights, ApiError> {
    let mut team_ids: Vec<i64> = picks.all().flat_map(|h| [h.a.team, h.b.team]).collect();
    if team_ids.is_empty() {
        return Ok(Highlights::default());
    }
    team_ids.sort_unstable();
    team_ids.dedup();
    let teams: HashMap<i64, Team> = teams::by_ids(conn, tenant, &team_ids)
        .await?
        .into_iter()
        .map(|t| (t.id, t.view()))
        .collect();
    let mut tournaments: Vec<i64> = picks.all().map(|h| h.series.0).collect();
    tournaments.sort_unstable();
    tournaments.dedup();
    let labels = db::tournament_labels(db, tenant, &tournaments).await?;
    let build = |h: &Option<HighlightRef>| {
        let h = h.as_ref()?;
        Some(Highlight {
            tournament: labels.get(&h.series.0)?.clone(),
            match_key: MatchKey {
                stage: h.series.1,
                local: h.series.2.clone(),
            }
            .public(),
            game: h.game,
            map: h.map.and_then(|m| maps.get(&m)).map(|n| StatisticsLabel {
                slug: n.slug.clone(),
                name: n.name.clone(),
            }),
            a: side(&teams, &h.a)?,
            b: side(&teams, &h.b)?,
            value: h.value,
            at: h.at,
        })
    };
    Ok(Highlights {
        biggest_win: build(&picks.biggest_win),
        biggest_loss: build(&picks.biggest_loss),
        closest: build(&picks.closest),
        most_frags: build(&picks.most_frags),
        upset: build(&picks.upset),
        comeback: build(&picks.comeback),
    })
}

fn side(teams: &HashMap<i64, Team>, s: &RefSide) -> Option<HighlightSide> {
    Some(HighlightSide {
        team: teams.get(&s.team)?.clone(),
        score: s.score,
        won: s.won,
        rating: s.rating,
        focus: s.focus,
    })
}

/// As pessoas `ids` por id.
async fn people(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &HashSet<i64>,
) -> Result<HashMap<i64, PersonLabel>, ApiError> {
    let ids: Vec<i64> = ids.iter().copied().collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(tenants::people(conn, tenant, &ids)
        .await?
        .into_iter()
        .map(|p| (p.user_id, p))
        .collect())
}

/// Os filtros pedidos na comunidade (ou no membro).
pub struct Asked {
    pub team_size: Option<i16>,
    pub player: Option<i64>,
    pub map: Option<String>,
    pub champion: Option<String>,
}

/// As estatísticas da comunidade na modalidade pedida (ou na de mais mapas).
pub async fn tenant(
    db: &PgPool,
    tenant: TenantId,
    asked: Asked,
) -> Result<TenantStatistics, ApiError> {
    let mut conn = db.acquire().await?;
    let sizes = db::tenant_sizes(db, tenant).await?;
    let team_size = chosen(&sizes, asked.team_size);
    let tournaments = match team_size {
        Some(size) => db::tenant_tournaments(db, tenant, size).await?,
        None => Vec::new(),
    };
    let duel = team_size == Some(1);
    let read = Read::new(db, &mut conn, tenant, &tournaments, None).await?;
    let present = tally::present(&read.input(duel), None);
    let people = people(&mut conn, tenant, &present.people).await?;
    let filter = Filter {
        who: asked
            .player
            .filter(|p| present.people.contains(p))
            .map(Who::Person),
        map: Read::find(&read.maps, &present.maps, asked.map.as_deref()),
        champion: Read::find(
            &read.champions,
            &present.champions,
            asked.champion.as_deref(),
        ),
    };
    let statistics = read
        .count(db, &mut conn, tenant, duel, &filter, &people)
        .await?;
    let (maps, champions) = read.options(&present);
    let mut players: Vec<PersonLabel> = people.into_values().collect();
    players.sort_by(|a, b| {
        a.nickname
            .to_lowercase()
            .cmp(&b.nickname.to_lowercase())
            .then(a.user_id.cmp(&b.user_id))
    });
    Ok(TenantStatistics {
        options: TenantOptions {
            team_sizes: sizes.iter().map(|(s, _)| *s).collect(),
            players,
            maps,
            champions,
        },
        filters: TenantFilters {
            team_size,
            player: asked.player.filter(|_| filter.who.is_some()),
            map: filter.map.and(asked.map),
            champion: filter.champion.and(asked.champion),
        },
        statistics,
    })
}

/// Os filtros pedidos no torneio.
pub struct TournamentAsked {
    pub stage: Option<i16>,
    pub team: Option<i64>,
    pub map: Option<String>,
    pub champion: Option<String>,
}

/// As estatísticas do torneio (da fase pedida, se tem jogo), com as opções
/// dos filtros do torneio inteiro.
pub async fn tournament(
    db: &PgPool,
    tournament: &StoredTournament,
    asked: TournamentAsked,
) -> Result<TournamentStatistics, ApiError> {
    let mut conn = db.acquire().await?;
    let tenant = tournament.tenant;
    let ids = [tournament.id.get()];
    let duel = tournament.setup.team_size == 1;
    let stages = db::played_stages(db, tournament.id).await?;
    let stage = asked.stage.filter(|s| stages.contains(s));
    let read = Read::new(db, &mut conn, tenant, &ids, stage).await?;
    // As opções saem do torneio inteiro, também com a fase filtrada.
    let whole = match stage {
        Some(_) => Some(db::load(db, &ids, None).await?),
        None => None,
    };
    let source = whole.as_ref().unwrap_or(&read.loaded);
    let whole_input = Input {
        games: &source.games,
        series: &source.series,
        veto: &source.veto,
        played: &source.played,
        lineups: &source.lineups,
        pools: &source.pools,
        ratings: &read.ratings,
        duel,
    };
    let present = tally::present(&whole_input, None);
    let played: HashSet<i64> = source
        .games
        .iter()
        .flat_map(|g| [g.side_a, g.side_b])
        .chain(source.series.iter().flat_map(|s| [s.side_a, s.side_b]))
        .collect();
    let teams: Vec<Team> = teams::seeded(&mut conn, tournament.id)
        .await?
        .into_iter()
        .filter(|t| played.contains(&t.id))
        .map(|t| t.view())
        .collect();
    let team = asked.team.filter(|t| played.contains(t));
    let filter = Filter {
        who: team.map(Who::Team),
        map: Read::find(&read.maps, &present.maps, asked.map.as_deref()),
        champion: Read::find(
            &read.champions,
            &present.champions,
            asked.champion.as_deref(),
        ),
    };
    let people = match filter.who {
        Some(_) => HashMap::new(),
        None => people(&mut conn, tenant, &present.people).await?,
    };
    let statistics = read
        .count(db, &mut conn, tenant, duel, &filter, &people)
        .await?;
    let (maps, champions) = read.options(&present);
    Ok(TournamentStatistics {
        options: TournamentOptions {
            stages,
            teams,
            maps,
            champions,
        },
        filters: TournamentFilters {
            stage,
            team,
            map: filter.map.and(asked.map),
            champion: filter.champion.and(asked.champion),
        },
        statistics,
    })
}

/// As estatísticas de `user` na comunidade, na modalidade pedida (ou na de
/// mais mapas dele): as da comunidade com ele como filtro de jogador, com as
/// opções das séries dele. `asked.player` não é lido.
pub async fn member(
    db: &PgPool,
    tenant: TenantId,
    user: i64,
    asked: Asked,
) -> Result<MemberStatistics, ApiError> {
    let mut conn = db.acquire().await?;
    let sizes = db::member_sizes(db, tenant, user).await?;
    let team_size = chosen(&sizes, asked.team_size);
    let tournaments = match team_size {
        Some(size) => db::tenant_tournaments(db, tenant, size).await?,
        None => Vec::new(),
    };
    let duel = team_size == Some(1);
    let read = Read::new(db, &mut conn, tenant, &tournaments, None).await?;
    let who = Who::Person(user);
    let present = tally::present(&read.input(duel), Some(who));
    let filter = Filter {
        who: Some(who),
        map: Read::find(&read.maps, &present.maps, asked.map.as_deref()),
        champion: Read::find(
            &read.champions,
            &present.champions,
            asked.champion.as_deref(),
        ),
    };
    let statistics = read
        .count(db, &mut conn, tenant, duel, &filter, &HashMap::new())
        .await?;
    let (maps, champions) = read.options(&present);
    Ok(MemberStatistics {
        options: MemberOptions {
            team_sizes: sizes.iter().map(|(s, _)| *s).collect(),
            maps,
            champions,
        },
        filters: MemberFilters {
            team_size,
            map: filter.map.and(asked.map),
            champion: filter.champion.and(asked.champion),
        },
        statistics,
    })
}

#[cfg(test)]
mod tests {
    use super::chosen;

    #[test]
    fn the_asked_size_if_it_exists_else_the_most_played() {
        let sizes = [(1, 10), (2, 30), (3, 30)];
        assert_eq!(chosen(&sizes, Some(3)), Some(3));
        assert_eq!(chosen(&sizes, Some(4)), Some(2));
        assert_eq!(chosen(&sizes, None), Some(2));
        assert_eq!(chosen(&[], Some(1)), None);
    }
}
