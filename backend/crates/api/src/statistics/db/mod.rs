//! O SQL das estatísticas: o escopo (modalidades, torneios, fases) aqui; o
//! que a contagem lê em `load`; os nomes (mapas, campeões, torneios) em
//! `labels`.

mod labels;
mod load;

use sqlx::PgPool;

use crate::{tenants::TenantId, tournaments::TournamentId};

pub use labels::{names, tournament_labels};
pub use load::{Loaded, load};

/// Mapas confirmados por modalidade (jogadores por time) nos torneios
/// iniciados do tenant, com as modalidades sem mapa também.
pub async fn tenant_sizes(db: &PgPool, tenant: TenantId) -> Result<Vec<(i16, i64)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select t.team_size, count(g.id) as "games!"
           from tournaments t
           left join match_games g on g.tournament_id = t.id and g.status = 'confirmed'
           where t.tenant_id = $1 and t.status in ('in_progress', 'finished')
           group by t.team_size
           order by t.team_size"#,
        tenant.get()
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.team_size, r.games)).collect())
}

/// Os torneios iniciados do tenant numa modalidade.
pub async fn tenant_tournaments(
    db: &PgPool,
    tenant: TenantId,
    team_size: i16,
) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select id from tournaments
           where tenant_id = $1 and team_size = $2 and status in ('in_progress', 'finished')"#,
        tenant.get(),
        team_size
    )
    .fetch_all(db)
    .await
}

/// Mapas confirmados de `user` por modalidade no tenant.
pub async fn member_sizes(
    db: &PgPool,
    tenant: TenantId,
    user: i64,
) -> Result<Vec<(i16, i64)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"select t.team_size, count(*) as "games!"
           from tournaments t
           join match_game_players p on p.tournament_id = t.id and p.user_id = $2
           join match_games g on g.id = p.game_id
           where t.tenant_id = $1 and g.status = 'confirmed'
           group by t.team_size
           order by t.team_size"#,
        tenant.get(),
        user
    )
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|r| (r.team_size, r.games)).collect())
}

/// As fases do torneio com algum mapa confirmado ou série decidida.
pub async fn played_stages(db: &PgPool, tournament: TournamentId) -> Result<Vec<i16>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"select stage as "stage!" from match_games where tournament_id = $1 and status = 'confirmed'
           union
           select stage from match_results where tournament_id = $1 and status = 'confirmed'
           order by 1"#,
        tournament.get()
    )
    .fetch_all(db)
    .await
}
