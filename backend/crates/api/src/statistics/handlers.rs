use axum::{Json, extract::State};

use super::{
    report::{self, Asked, TournamentAsked},
    types::{
        TenantStatistics, TenantStatisticsQuery, TournamentStatistics, TournamentStatisticsQuery,
    },
};
use crate::{
    AppState,
    shared::{ApiError, ErrorBody, PathParams, QueryParams},
    tenants::TenantMember,
    tournaments::{TournamentPath, find_visible},
};

#[utoipa::path(
    get,
    path = "/tenants/{slug}/statistics",
    tag = "statistics",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        TenantStatisticsQuery,
    ),
    responses(
        (status = OK, body = TenantStatistics, description = "Os torneios iniciados da comunidade numa modalidade (a pedida, se houver torneio nela; senão, a de mais mapas), sob os filtros de jogador, mapa e campeão combinados: só mapas confirmados e séries decididas, com o veto contado pelo que valeu (o desfeito não conta) e o campeão que jogou (a correção da organização por cima do draft). Filtro que não vale na modalidade é ignorado (`filters` diz o aplicado). Traz as opções de cada filtro"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
    )
)]
pub async fn tenant_statistics(
    State(state): State<AppState>,
    member: TenantMember,
    QueryParams(query): QueryParams<TenantStatisticsQuery>,
) -> Result<Json<TenantStatistics>, ApiError> {
    let asked = Asked {
        team_size: query.team_size,
        player: query.player,
        map: query.map,
        champion: query.champion,
    };
    Ok(Json(report::tenant(&state.db, member.tenant, asked).await?))
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/tournaments/{tournament}/statistics",
    tag = "statistics",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        TournamentStatisticsQuery,
    ),
    responses(
        (status = OK, body = TournamentStatistics, description = "O torneio (ou uma fase), ao vivo e igual para todos, sob os filtros de time (no duelo, o jogador), mapa e campeão combinados; com as opções de cada filtro, do torneio inteiro. Filtro que não vale no torneio é ignorado (`filters` diz o aplicado)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path, request.invalid_query"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
    )
)]
pub async fn tournament_statistics(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
    QueryParams(query): QueryParams<TournamentStatisticsQuery>,
) -> Result<Json<TournamentStatistics>, ApiError> {
    let tournament =
        find_visible(&mut *state.db.acquire().await?, &member, &path.tournament).await?;
    let asked = TournamentAsked {
        stage: query.stage,
        team: query.team,
        map: query.map,
        champion: query.champion,
    };
    Ok(Json(
        report::tournament(&state.db, &tournament, asked).await?,
    ))
}
