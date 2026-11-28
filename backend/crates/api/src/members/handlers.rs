use axum::{Json, extract::State, http::StatusCode};
use sqlx::PgConnection;

use super::{
    db, departure, history,
    types::{ListedMember, Member, MemberPath, SetNickname, SetRole, UpdateMyMembership},
};
use crate::{
    AppState,
    audit::{self, Action, Actor, Changes, Target},
    outbox::{self, Event},
    shared::{ApiError, ErrorBody, JsonBody, PathParams},
    tenants::{
        self, DuringDeletion, MyTenant, Organizer, Owner, Role, TenantId, TenantMember,
        validate_nickname,
    },
};

#[utoipa::path(
    patch,
    path = "/tenants/{slug}/me",
    tag = "tenants",
    params(("slug" = String, Path, description = "Slug do tenant")),
    request_body = UpdateMyMembership,
    responses(
        (status = OK, body = MyTenant, description = "Apelido atualizado"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "member.nickname_invalid, request.invalid_body"),
    )
)]
pub async fn update_my_membership(
    State(state): State<AppState>,
    member: TenantMember,
    JsonBody(body): JsonBody<UpdateMyMembership>,
) -> Result<Json<MyTenant>, ApiError> {
    let nickname = validate_nickname(&body.nickname)?;
    let mut tx = state.db.begin().await?;
    let by = member.audit(Action::MemberNicknameChanged);
    save_nickname(&mut tx, by, member.tenant, member.user.id, &nickname).await?;
    tx.commit().await?;
    Ok(Json(MyTenant {
        nickname,
        ..member.into()
    }))
}

#[utoipa::path(
    put,
    path = "/tenants/{slug}/members/{user_id}/nickname",
    tag = "tenants",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("user_id" = i64, Path, description = "Id do usuário membro"),
    ),
    request_body = SetNickname,
    responses(
        (status = OK, body = Member, description = "Apelido do membro trocado (só o owner pode; o dele mesmo também)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, member.not_found (não é membro ativo)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "member.nickname_invalid, request.invalid_body"),
    )
)]
pub async fn set_member_nickname(
    State(state): State<AppState>,
    owner: TenantMember<Owner>,
    PathParams(path): PathParams<MemberPath>,
    JsonBody(body): JsonBody<SetNickname>,
) -> Result<Json<Member>, ApiError> {
    let nickname = validate_nickname(&body.nickname)?;
    let mut tx = state.db.begin().await?;
    let by = owner.audit(Action::MemberNicknameChanged);
    if !save_nickname(&mut tx, by, owner.tenant, path.user_id, &nickname).await? {
        return Err(ApiError::not_found("member.not_found"));
    }
    tx.commit().await?;

    db::list(&state.db, owner.tenant, Some(path.user_id))
        .await?
        .pop()
        .map(Json)
        .ok_or(ApiError::not_found("member.not_found"))
}

/// Grava o apelido de `user_id` e, se mudou, o evento `by`; `false` se ele
/// não é membro ativo (nada muda).
async fn save_nickname(
    conn: &mut PgConnection,
    by: audit::Entry,
    tenant: TenantId,
    user_id: i64,
    nickname: &str,
) -> Result<bool, ApiError> {
    let Some(before) = db::set_nickname(conn, tenant, user_id, nickname).await? else {
        return Ok(false);
    };
    if before != nickname {
        let entry = by
            .target(Target::user(user_id))
            .changes(Changes::new().set("nickname", before, nickname));
        audit::record(conn, entry).await?;
    }
    tenants::changed(conn, tenant).await?;
    Ok(true)
}

#[utoipa::path(
    delete,
    path = "/tenants/{slug}/me",
    tag = "tenants",
    params(("slug" = String, Path, description = "Slug do tenant")),
    responses(
        (status = NO_CONTENT, description = "Saiu da comunidade: perde o acesso, sai das inscrições dos torneios que não começaram. Nos torneios iniciados, o nome continua na chave; nos em andamento, desiste: cada partida pronta com ele, agora ou depois, vira W.O. para o adversário. Volta por convite, como player, com o apelido de antes. Vale também com a exclusão da comunidade agendada"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "member.owner_must_transfer (o owner transfere a posse antes)"),
    )
)]
pub async fn leave_tenant(
    State(state): State<AppState>,
    DuringDeletion(member): DuringDeletion,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    departure::depart(
        &mut tx,
        member.tenant,
        &member.name,
        member.user.id,
        None,
        Actor::User(member.user.id),
        departure::check_leave,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/tenants/{slug}/members/{user_id}",
    tag = "tenants",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("user_id" = i64, Path, description = "Id do usuário membro"),
    ),
    responses(
        (status = NO_CONTENT, description = "Membro removido (o owner remove qualquer um; o organizer, só players): fica como quem saiu sozinho"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (player, ou organizer removendo organizer)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, member.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "member.is_owner (ninguém remove o owner), member.remove_self (para sair, DELETE /tenants/{slug}/me)"),
    )
)]
pub async fn remove_member(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<MemberPath>,
) -> Result<StatusCode, ApiError> {
    if path.user_id == member.user.id {
        return Err(ApiError::conflict("member.remove_self"));
    }
    let mut tx = state.db.begin().await?;
    let by = member.role;
    departure::depart(
        &mut tx,
        member.tenant,
        &member.name,
        path.user_id,
        Some(member.user.id),
        Actor::User(member.user.id),
        |target| departure::check_removal(by, target),
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/members",
    tag = "tenants",
    params(("slug" = String, Path, description = "Slug do tenant")),
    responses(
        (status = OK, body = Vec<ListedMember>, description = "Membros: owner, organizers e players, cada grupo por apelido, com os títulos de cada um"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found"),
    )
)]
pub async fn list_members(
    State(state): State<AppState>,
    member: TenantMember,
) -> Result<Json<Vec<ListedMember>>, ApiError> {
    let members = db::list(&state.db, member.tenant, None).await?;
    let mut conn = state.db.acquire().await?;
    let titles = history::titles(&mut conn, &member).await?;
    Ok(Json(
        members
            .into_iter()
            .map(|m| ListedMember {
                titles: titles.get(&m.user_id).copied().unwrap_or(0),
                member: m,
            })
            .collect(),
    ))
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/members/{user_id}",
    tag = "tenants",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("user_id" = i64, Path, description = "Id do usuário membro"),
    ),
    responses(
        (status = OK, body = Member, description = "O membro na comunidade (o cabeçalho da página dele; as abas têm as rotas `.../tournaments`, `.../career`, `.../games` e `.../opponents`)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, member.not_found (não é membro ativo: nunca foi, saiu ou foi removido)"),
    )
)]
pub async fn get_member(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<MemberPath>,
) -> Result<Json<Member>, ApiError> {
    db::list(&state.db, member.tenant, Some(path.user_id))
        .await?
        .pop()
        .map(Json)
        .ok_or(ApiError::not_found("member.not_found"))
}

#[utoipa::path(
    put,
    path = "/tenants/{slug}/members/{user_id}/role",
    tag = "tenants",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("user_id" = i64, Path, description = "Id do usuário membro"),
    ),
    request_body = SetRole,
    responses(
        (status = OK, body = Member, description = "Papel trocado (só o owner pode)"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, member.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "member.is_owner (o papel do owner não muda)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn set_member_role(
    State(state): State<AppState>,
    owner: TenantMember<Owner>,
    PathParams(path): PathParams<MemberPath>,
    JsonBody(body): JsonBody<SetRole>,
) -> Result<Json<Member>, ApiError> {
    let user_id = path.user_id;
    let current = db::role_of(&state.db, owner.tenant, user_id)
        .await?
        .ok_or(ApiError::not_found("member.not_found"))?;
    if current == Role::Owner {
        return Err(ApiError::conflict("member.is_owner"));
    }

    let role: Role = body.role.into();
    let mut tx = state.db.begin().await?;
    db::set_role(&mut tx, owner.tenant, user_id, role).await?;
    if role != current {
        let entry = owner
            .audit(Action::MemberRoleChanged)
            .target(Target::user(user_id))
            .changes(Changes::new().set("role", current, role));
        audit::record(&mut tx, entry).await?;
    }
    tenants::changed(&mut tx, owner.tenant).await?;
    // Organizer vê rascunhos: "Seus torneios" dele pode mudar.
    outbox::emit(&mut tx, Event::me([user_id])).await?;
    tx.commit().await?;

    db::list(&state.db, owner.tenant, Some(user_id))
        .await?
        .pop()
        .map(Json)
        .ok_or(ApiError::not_found("member.not_found"))
}
