//! A rota de juntar dois times do TDM em andamento (`teams::merge_teams`): o
//! outro time desiste, e os W.O. dele saem pela chave, como na desistência
//! marcada pelo organizador.

use axum::{Json, extract::State};

use super::withdrawal::after_due;
use crate::{
    AppState, matches,
    shared::{ApiError, ErrorBody, JsonBody, PathParams},
    teams::{self, TeamFormation, TeamMerge, TeamPath},
    tenants::{Organizer, TenantMember},
    tournaments,
};

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/teams/{team}/merge",
    tag = "lifecycle",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("team" = i64, Path, description = "Id do time que fica na chave e recebe os jogadores"),
    ),
    request_body = TeamMerge,
    responses(
        (status = OK, body = TeamFormation, description = "Com o torneio em andamento, os `players` do time `from` vêm para este time e `from` desiste, na mesma ação: como na desistência marcada pelo organizador, cada partida pronta dele, agora ou depois, vira W.O. (no suíço, mantém os pontos e não é mais pareado), e não se desfaz. Quem não vem continua no time desistido (pode entrar depois numa substituição). Se este time tem quem saiu da comunidade e eles não cabem com os que chegam, saem do time (ficam sem time), o primeiro inscrito antes. O capitão que sai de `from` passa a capitania; quem vem recebe o aviso `team.moved`"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (só organizer ou owner)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, team.not_found (este ou o outro)"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.not_tdm, tournament.not_in_progress, team.not_in_bracket, team.withdrawn (este ou o outro), team.full {max} (este time não tem vaga, ou vêm mais jogadores que as vagas)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "team.merge_invalid (o outro time é este), team.member_invalid (ninguém, repetido, ou quem não é jogador do outro time na comunidade), request.invalid_body"),
    )
)]
pub async fn merge_teams(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TeamPath>,
    JsonBody(body): JsonBody<TeamMerge>,
) -> Result<Json<TeamFormation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let locked = tournaments::find_for_update(&mut tx, member.tenant, &path.tournament, None)
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    let t = after_due(&mut tx, locked, None).await?;
    teams::merge_teams(&mut tx, &t, member.user.id, path.team, &body).await?;
    matches::settle_withdrawals(&mut tx, &t).await?;
    tournaments::changed(&mut tx, t.id).await?;
    // O time que fica pode se completar ou seguir desfalcado; o outro desistiu.
    teams::lineup_changed(&mut tx, &t).await?;
    let formation = teams::formation(&mut tx, &t).await?;
    tx.commit().await?;
    Ok(Json(formation))
}
