//! Monta cada resposta: lê (`db`) e conta (`tally`).

use sqlx::PgPool;

use super::{
    db,
    tally::{self, Focus},
    types::{FocusStatistics, MemberStatistics, Statistics, TenantStatistics},
};
use crate::{
    shared::ApiError,
    teams::{self, Team},
    tenants::TenantId,
    tournaments::TournamentId,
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

async fn overall(
    db: &PgPool,
    tournaments: &[i64],
    stage: Option<i16>,
) -> Result<Statistics, ApiError> {
    let loaded = db::load(db, tournaments, stage).await?;
    let (maps, champions) = db::names(db).await?;
    Ok(tally::overall(
        &loaded.games,
        &loaded.series,
        &loaded.veto,
        &loaded.pools,
        &maps,
        &champions,
    ))
}

/// As estatísticas da comunidade na modalidade `asked` (ou na de mais mapas).
pub async fn tenant(
    db: &PgPool,
    tenant: TenantId,
    asked: Option<i16>,
) -> Result<TenantStatistics, ApiError> {
    let sizes = db::tenant_sizes(db, tenant).await?;
    let team_size = chosen(&sizes, asked);
    let tournaments = match team_size {
        Some(size) => db::tenant_tournaments(db, tenant, size).await?,
        None => Vec::new(),
    };
    Ok(TenantStatistics {
        team_sizes: sizes.iter().map(|(s, _)| *s).collect(),
        team_size,
        statistics: overall(db, &tournaments, None).await?,
    })
}

/// As estatísticas do torneio (da fase `stage`, se vier) e, com `team`, as
/// dele; e os times que jogaram, para escolher.
pub struct TournamentReport {
    pub stages: Vec<i16>,
    pub statistics: Statistics,
    pub teams: Vec<Team>,
    pub team: Option<FocusStatistics>,
}

pub async fn tournament(
    db: &PgPool,
    tournament: TournamentId,
    stage: Option<i16>,
    team: Option<i64>,
) -> Result<TournamentReport, ApiError> {
    let stages = db::played_stages(db, tournament).await?;
    let ids = [tournament.get()];
    let loaded = db::load(db, &ids, stage).await?;
    let (maps, champions) = db::names(db).await?;
    let statistics = tally::overall(
        &loaded.games,
        &loaded.series,
        &loaded.veto,
        &loaded.pools,
        &maps,
        &champions,
    );
    // Os times do torneio que aparecem em algum mapa, série ou veto, na
    // ordem do seed (com a fase filtrada, lidos do torneio inteiro).
    let whole = match stage {
        Some(_) => Some(db::load(db, &ids, None).await?),
        None => None,
    };
    let played: std::collections::HashSet<i64> = whole
        .as_ref()
        .unwrap_or(&loaded)
        .sides
        .values()
        .flat_map(|(a, b)| [*a, *b])
        .collect();
    let teams: Vec<Team> = teams::seeded(&mut *db.acquire().await?, tournament)
        .await?
        .into_iter()
        .filter(|t| played.contains(&t.id))
        .map(|t| t.view())
        .collect();
    let team = team.filter(|t| played.contains(t)).map(|t| {
        tally::focused(
            &Focus::Team(t),
            &loaded.games,
            &loaded.veto,
            &loaded.sides,
            &maps,
            &champions,
        )
    });
    Ok(TournamentReport {
        stages,
        statistics,
        teams,
        team,
    })
}

/// Os mapas e campeões de `user` na comunidade, na modalidade `asked` (ou na
/// de mais mapas dele).
pub async fn member(
    db: &PgPool,
    tenant: TenantId,
    user: i64,
    asked: Option<i16>,
) -> Result<MemberStatistics, ApiError> {
    let sizes = db::member_sizes(db, tenant, user).await?;
    let team_size = chosen(&sizes, asked);
    let Some(size) = team_size else {
        return Ok(MemberStatistics {
            team_sizes: Vec::new(),
            team_size: None,
            statistics: FocusStatistics::default(),
        });
    };
    let tournaments = db::tenant_tournaments(db, tenant, size).await?;
    let lineup = db::lineup(db, &tournaments, user).await?;
    let loaded = db::load(db, &tournaments, None).await?;
    let (maps, champions) = db::names(db).await?;
    Ok(MemberStatistics {
        team_sizes: sizes.iter().map(|(s, _)| *s).collect(),
        team_size,
        statistics: tally::focused(
            &Focus::Person { user, lineup },
            &loaded.games,
            &loaded.veto,
            &loaded.sides,
            &maps,
            &champions,
        ),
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
