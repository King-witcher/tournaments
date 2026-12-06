use axum::{Json, extract::State};

use super::types::TeamPage;
use crate::{
    AppState,
    matches::{self, Place},
    my_tournaments::Situation,
    shared::{ApiError, ErrorBody, PathParams},
    teams::{self, StoredMember, StoredTeam, TeamPath},
    tenants::TenantMember,
    tournaments::find_visible,
};

const TEAM_NOT_FOUND: ApiError = ApiError::not_found("team.not_found");

#[utoipa::path(
    get,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}",
    tag = "teams",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time"),
    ),
    responses(
        (status = OK, body = TeamPage, description = "O time, quem já jogou por ele, a situação no torneio e as séries (as confirmações por tempo vencidas são aplicadas antes)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found (também no duelo, em que o time é a pessoa)"),
    )
)]
pub async fn get_team_page(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TeamPath>,
) -> Result<Json<TeamPage>, ApiError> {
    let mut conn = state.db.acquire().await?;
    let tournament = find_visible(&mut conn, &member, &path.tournament).await?;
    let team = teams::find_team(&mut conn, tournament.id, path.team)
        .await?
        .filter(|t| !t.solo)
        .ok_or(TEAM_NOT_FOUND)?;
    let former = teams::former_players(&mut conn, tournament.id, team.id).await?;
    let campaign = matches::team_campaign(&mut conn, &member, tournament, team.id).await?;
    let (situation, placement, stage) = match campaign.place {
        None | Some((Place::Missed, _)) => (None, None, None),
        Some((place, stage)) => {
            let (situation, placement) = Situation::in_bracket(place, true);
            (Some(situation), placement, u16::try_from(stage).ok())
        }
    };
    Ok(Json(TeamPage {
        team: StoredTeam::view(&team),
        former_players: former.iter().map(StoredMember::view).collect(),
        situation,
        stage,
        placement,
        series: campaign.series,
        opponents: campaign.opponents,
    }))
}
