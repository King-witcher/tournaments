use std::time::Duration;

use axum::{Json, extract::State, http::StatusCode};
use chrono::{DateTime, Utc};

use super::{
    db, images,
    policy::Actor,
    post::{self, Limits, Post},
    status,
    types::{
        NewTicket, NewTicketMessage, NewTicketUpload, Ticket, TicketCreated, TicketList,
        TicketPath, TicketSettings, TicketUpload,
    },
    view,
};
use crate::{
    AppState,
    auth::AccountAudit,
    shared::{ApiError, ErrorBody, ImageType, JsonBody, PathParams, Storage},
    tenants::{Organizer, TenantMember},
    tournaments::{TournamentPath, find_visible},
};

/// Título do chamado, em caracteres (o mesmo check está na tabela).
pub const MAX_TITLE: usize = 120;
/// Cada mensagem, a descrição inclusive (o mesmo check está na tabela).
pub const MAX_BODY: usize = 4000;
/// Imagens por mensagem (o mesmo limite está no banco).
pub const MAX_IMAGES: u8 = 4;
/// Tamanho máximo de uma imagem (o mesmo check está na tabela).
pub const MAX_BYTES: u32 = 2 * 1024 * 1024;
/// Chamados abertos de uma pessoa num torneio: quem tem mais a dizer escreve
/// no que já abriu.
pub const MAX_OPEN_PER_PERSON: i64 = 3;
/// Mensagens de quem não é da organização numa hora, nos chamados da
/// comunidade (abrir conta uma): cada uma avisa alguém da organização.
pub const MAX_MESSAGES_PER_HOUR: i64 = 20;
/// URLs de upload que uma pessoa pede numa hora, em todas as comunidades.
const MAX_UPLOADS_PER_HOUR: i32 = 30;
/// Validade da URL de upload.
const UPLOAD_EXPIRES: Duration = Duration::from_secs(10 * 60);

const LIMITS: Limits = Limits {
    title: MAX_TITLE,
    body: MAX_BODY,
    images: MAX_IMAGES,
    open_per_person: MAX_OPEN_PER_PERSON,
    messages_per_hour: MAX_MESSAGES_PER_HOUR,
};
pub const NOT_FOUND: ApiError = ApiError::not_found("ticket.not_found");
pub const NOT_CONFIGURED: ApiError = ApiError::new(
    StatusCode::SERVICE_UNAVAILABLE,
    "ticket.images_not_configured",
);

fn storage(state: &AppState) -> Result<&Storage, ApiError> {
    state.storage.as_ref().ok_or(NOT_CONFIGURED)
}

/// Conta o upload de `user` na hora de `now`. Erro: 429
/// `ticket.too_many_uploads` `{max}` com a hora já cheia.
async fn count_upload(
    conn: &mut sqlx::PgConnection,
    user: i64,
    now: DateTime<Utc>,
) -> Result<(), ApiError> {
    let second = now.timestamp();
    let hour = DateTime::from_timestamp(second - second.rem_euclid(3600), 0).unwrap_or(now);
    if db::count_upload(conn, user, hour).await? > MAX_UPLOADS_PER_HOUR {
        return Err(
            ApiError::new(StatusCode::TOO_MANY_REQUESTS, "ticket.too_many_uploads")
                .with_params([("max", i64::from(MAX_UPLOADS_PER_HOUR))]),
        );
    }
    Ok(())
}

#[utoipa::path(
    get,
    path = "/tickets/settings",
    tag = "tickets",
    responses(
        (status = OK, body = TicketSettings, description = "Se os chamados aceitam imagens nesta API (o bucket está configurado) e os limites de cada uma. Pública, sem sessão"),
    )
)]
pub async fn get_ticket_settings(State(state): State<AppState>) -> Json<TicketSettings> {
    Json(TicketSettings {
        images: state.storage.is_some(),
        max_bytes: MAX_BYTES,
        max_images: MAX_IMAGES,
        content_types: ImageType::ALL.to_vec(),
    })
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    responses(
        (status = OK, body = TicketList, description = "Os chamados do torneio: para organizer e owner, todos; para os outros, os que abriram. Abertos primeiro, da última mensagem mais recente. Muda pelo canal da pessoa (`me`)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
    )
)]
pub async fn list_tickets(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
) -> Result<Json<TicketList>, ApiError> {
    let mut conn = state.db.acquire().await?;
    let t = find_visible(&mut conn, &member, &path.tournament).await?;
    let actor = Actor::of(&member);
    let only = (!actor.staff).then_some(actor.user_id);
    let rows = db::rows(&mut conn, member.tenant, t.id, None, only).await?;
    Ok(Json(TicketList {
        organizer: actor.staff,
        tickets: rows
            .into_iter()
            .map(|r| view::summary(r, actor.user_id))
            .collect(),
    }))
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    request_body = NewTicket,
    responses(
        (status = CREATED, body = TicketCreated, description = "Chamado aberto, com a descrição como primeira mensagem e as imagens dela (até 4, já enviadas ao bucket). Qualquer membro que vê o torneio abre; a organização é avisada"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "ticket.too_many_open {max} (chamados abertos de quem abre neste torneio), ticket.upload_missing (uma imagem não chegou ao bucket), tenant.deletion_scheduled"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "ticket.title_invalid {max}, ticket.body_invalid {max}, ticket.too_many_images {max}, ticket.image_not_found (upload de outra pessoa, de outro torneio, já usado, repetido ou pedido há mais de um dia; a URL vencida não importa, se o arquivo chegou), ticket.upload_invalid (chegou outro tipo ou tamanho: o upload é descartado), ticket.match_not_found (a série não existe no torneio)"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "ticket.too_many_messages {max} (mensagens desta hora nos chamados da comunidade; a organização não tem limite)"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "ticket.images_not_configured (imagens com a API sem o bucket)"),
    )
)]
pub async fn create_ticket(
    State(state): State<AppState>,
    member: TenantMember,
    req: AccountAudit,
    PathParams(path): PathParams<TournamentPath>,
    JsonBody(body): JsonBody<NewTicket>,
) -> Result<(StatusCode, Json<TicketCreated>), ApiError> {
    let new = Post::check(&body.body, &body.images, req, LIMITS)?;
    let title = post::title(&body.title, LIMITS)?;
    let number = post::open(
        &state,
        &member,
        &path.tournament,
        &title,
        body.match_key.as_deref(),
        new,
        LIMITS,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(TicketCreated { number })))
}

#[utoipa::path(
    get,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    responses(
        (status = OK, body = Ticket, description = "O chamado com a conversa e o que quem vê pode fazer. Só quem abriu e a organização veem; a série, só a organização"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found (também o de outra pessoa)"),
    )
)]
pub async fn get_ticket(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TicketPath>,
) -> Result<Json<Ticket>, ApiError> {
    let mut conn = state.db.acquire().await?;
    let t = find_visible(&mut conn, &member, &path.tournament).await?;
    let actor = Actor::of(&member);
    let row = db::rows(&mut conn, member.tenant, t.id, Some(path.ticket), None)
        .await?
        .into_iter()
        .next()
        .filter(|row| actor.sees(&view::state(row)))
        .ok_or(NOT_FOUND)?;
    let messages = db::messages(&mut conn, row.id).await?;
    let images = db::images(&mut conn, row.id).await?;
    let storage = state.storage.as_ref();
    let ticket = view::detail(row, messages, &images, storage, actor, Utc::now());
    Ok(Json(ticket))
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/messages",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    request_body = NewTicketMessage,
    responses(
        (status = NO_CONTENT, description = "Mensagem no chamado aberto, com até 4 imagens já enviadas ao bucket. A de quem abriu avisa quem assumiu (sem ninguém, a organização); a da organização avisa quem abriu"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "ticket.closed, ticket.upload_missing, tenant.deletion_scheduled"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "ticket.body_invalid {max}, ticket.too_many_images {max}, ticket.image_not_found, ticket.upload_invalid"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "ticket.too_many_messages {max}"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "ticket.images_not_configured"),
    )
)]
pub async fn post_ticket_message(
    State(state): State<AppState>,
    member: TenantMember,
    req: AccountAudit,
    PathParams(path): PathParams<TicketPath>,
    JsonBody(body): JsonBody<NewTicketMessage>,
) -> Result<StatusCode, ApiError> {
    let new = Post::check(&body.body, &body.images, req, LIMITS)?;
    post::reply(&state, &member, &path, new, LIMITS).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/uploads",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
    ),
    request_body = NewTicketUpload,
    responses(
        (status = CREATED, body = TicketUpload, description = "URL para o navegador mandar a imagem direto ao bucket (PUT com o Content-Type dado, `If-None-Match: *` e exatamente `size` bytes, uma vez, em 10 minutos); depois, o `id` vai em `images` do chamado novo ou da mensagem. Quem pode abrir chamado no torneio pede"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tenant.deletion_scheduled"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "ticket.image_size_invalid {max} (bytes), request.invalid_body (tipo fora de image/webp e image/jpeg)"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "ticket.too_many_uploads {max} (uploads pedidos nesta hora, em todas as comunidades, usados ou não)"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "ticket.images_not_configured (a API está sem o bucket)"),
    )
)]
pub async fn create_ticket_upload(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TournamentPath>,
    JsonBody(body): JsonBody<NewTicketUpload>,
) -> Result<(StatusCode, Json<TicketUpload>), ApiError> {
    let storage = storage(&state)?;
    if !(1..=MAX_BYTES).contains(&body.size) {
        return Err(ApiError::invalid("ticket.image_size_invalid")
            .with_params([("max", i64::from(MAX_BYTES))]));
    }
    let now = Utc::now();
    let mut tx = state.db.begin().await?;
    let t = find_visible(&mut tx, &member, &path.tournament).await?;
    count_upload(&mut tx, member.user.id, now).await?;
    let kind = body.content_type;
    let key = images::new_key(&member.slug, &t.slug, kind);
    let expires_at = now + UPLOAD_EXPIRES;
    let new = db::NewUpload {
        tenant: member.tenant,
        tournament: t.id,
        object_key: &key,
        kind,
        size: body.size,
        user: member.user.id,
        expires_at,
    };
    let id = db::insert_upload(&mut tx, new).await?;
    tx.commit().await?;
    let url = storage.put_url(
        &key,
        kind.mime(),
        body.size.into(),
        None,
        UPLOAD_EXPIRES,
        now,
    );
    let upload = TicketUpload {
        id,
        url: url.into(),
        content_type: kind,
        expires_at,
    };
    Ok((StatusCode::CREATED, Json(upload)))
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/assignment",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Quem pede assumiu o chamado (ou já tinha assumido). Só organizer e owner; os outros da organização continuam respondendo"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden (não é da organização)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "ticket.already_assigned {name} (outra pessoa da organização assumiu antes; `name` é o apelido dela), ticket.closed, tenant.deletion_scheduled"),
    )
)]
pub async fn assign_ticket(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TicketPath>,
) -> Result<StatusCode, ApiError> {
    status::assign(&state, &member, &path).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/assignment",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Quem tinha assumido liberou o chamado: fica sem ninguém (e volta à lista de pendências da organização)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden, ticket.not_assignee (quem pede não assumiu este chamado)"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "ticket.closed, tenant.deletion_scheduled"),
    )
)]
pub async fn release_ticket(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TicketPath>,
) -> Result<StatusCode, ApiError> {
    status::release(&state, &member, &path).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/close",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Chamado fechado (ou já estava). Fecham quem abriu e a organização; fechado pela organização, quem abriu é avisado"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tenant.deletion_scheduled"),
    )
)]
pub async fn close_ticket(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TicketPath>,
) -> Result<StatusCode, ApiError> {
    status::set_open(&state, &member, &path, false).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/reopen",
    tag = "tickets",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("ticket" = i32, Path, description = "Número do chamado no torneio"),
    ),
    responses(
        (status = NO_CONTENT, description = "Chamado aberto de novo (ou já estava), com quem tinha assumido. Reabrem quem abriu e a organização; reaberto pela organização, quem abriu é avisado"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, ticket.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "ticket.too_many_open {max} (quem abriu já tem o máximo de chamados abertos), tenant.deletion_scheduled"),
    )
)]
pub async fn reopen_ticket(
    State(state): State<AppState>,
    member: TenantMember,
    PathParams(path): PathParams<TicketPath>,
) -> Result<StatusCode, ApiError> {
    status::set_open(&state, &member, &path, true).await?;
    Ok(StatusCode::NO_CONTENT)
}
