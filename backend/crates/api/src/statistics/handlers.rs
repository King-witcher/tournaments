use axum::{Json, extract::State};

use super::{
    report,
    types::{ModalityQuery, TenantStatistics, TournamentStatistics, TournamentStatisticsQuery},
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
        ModalityQuery,
    ),
    responses(
        (status = OK, body = TenantStatistics, description = "Mapas, campeões e o resumo dos torneios iniciados da comunidade numa modalidade (a pedida, se houver torneio nela; senão, a de mais mapas): só mapas confirmados e séries decididas, com o veto contado pelo que valeu (o desfeito não conta)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
    )
)]
pub async fn tenant_statistics(
    State(state): State<AppState>,
    member: TenantMember,
    QueryParams(query): QueryParams<ModalityQuery>,
) -> Result<Json<TenantStatistics>, ApiError> {
    Ok(Json(
        report::tenant(&state.db, member.tenant, query.team_size).await?,
    ))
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
        (status = OK, body = TournamentStatistics, description = "Mapas, campeões e o resumo do torneio (ou de uma fase), ao vivo e iguais para todos, os times que jogaram e, com `team`, os mapas e campeões dele"),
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
    let r = report::tournament(&state.db, tournament.id, query.stage, query.team).await?;
    Ok(Json(TournamentStatistics {
        stages: r.stages,
        stage: query.stage,
        statistics: r.statistics,
        teams: r.teams,
        team: r.team,
    }))
}
