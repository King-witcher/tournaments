//! O tratamento do feedback na área de administração (`/admin/feedback`), só
//! para superadmin: a lista, o detalhe (a página marca como visto ao abrir), o estado, a
//! nota interna, assumir e liberar, e excluir.

use axum::{Json, extract::State, http::StatusCode};
use chrono::Utc;

use super::{
    db,
    types::{
        FeedbackAssignment, FeedbackDetail, FeedbackImage, FeedbackNoteBody, FeedbackPage,
        FeedbackPath, FeedbackPerson, FeedbackQuery, FeedbackStatusBody,
    },
};
use crate::{
    AppState,
    audit::{self, Action, Entry, Target, TargetType},
    auth::SuperAdmin,
    shared::{ApiError, ErrorBody, JsonBody, PathParams, QueryParams, text::clean_long_text},
};

/// Feedbacks por página da lista.
const PAGE_SIZE: i64 = 25;
/// Caracteres da nota interna (o mesmo check está na tabela).
const MAX_NOTE: usize = 5000;

const NOT_FOUND: ApiError = ApiError::not_found("feedback.not_found");

fn found(done: bool) -> Result<StatusCode, ApiError> {
    if done {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(NOT_FOUND)
    }
}

#[utoipa::path(
    get,
    path = "/admin/feedback",
    tag = "admin",
    params(FeedbackQuery),
    responses(
        (status = OK, body = FeedbackPage, description = "Uma página (25) dos feedbacks com o estado do filtro, do mais novo. Página além do fim: vazia, com o total"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_query (página abaixo de 1, estado desconhecido)"),
        (status = NOT_FOUND, description = "Sem corpo: quem pede não é superadmin (ou não entrou), como numa rota que não existe"),
    )
)]
pub async fn list_feedback(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    QueryParams(query): QueryParams<FeedbackQuery>,
) -> Result<Json<FeedbackPage>, ApiError> {
    let page = query.page.unwrap_or(1);
    if page < 1 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "request.invalid_query",
        ));
    }
    let statuses = query.status.unwrap_or_default().statuses();
    let offset = (page - 1).saturating_mul(PAGE_SIZE);
    let (items, total) = db::page(&state.db, &statuses, PAGE_SIZE, offset).await?;
    Ok(Json(FeedbackPage {
        total,
        page,
        page_size: PAGE_SIZE,
        items,
    }))
}

#[utoipa::path(
    get,
    path = "/admin/feedback/{id}",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    responses(
        (status = OK, body = FeedbackDetail, description = "O feedback inteiro, com a URL de leitura assinada de cada imagem. Ler não muda o estado (abrir a página chama `POST ./seen`)"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
    )
)]
pub async fn get_feedback(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
) -> Result<Json<FeedbackDetail>, ApiError> {
    let d = db::detail(&state.db, path.id).await?.ok_or(NOT_FOUND)?;
    let stored = db::images_of(&state.db, d.id).await?;
    let now = Utc::now();
    let images = match &state.storage {
        Some(storage) => stored
            .iter()
            .map(|(id, key, kind)| FeedbackImage {
                id: *id,
                url: storage.get_url(key, now).into(),
                content_type: *kind,
            })
            .collect(),
        None => Vec::new(),
    };
    Ok(Json(FeedbackDetail {
        id: d.id,
        title: d.title,
        message: d.message,
        status: d.status,
        note: d.note,
        author: d.author,
        assignee: d.assignee,
        context: d.context,
        images,
        image_count: stored.len() as i64,
        created_at: d.created_at,
    }))
}

#[utoipa::path(
    put,
    path = "/admin/feedback/{id}/status",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    request_body = FeedbackStatusBody,
    responses(
        (status = NO_CONTENT, description = "Estado trocado (qualquer um para qualquer um: `resolved` marca resolvido, e de volta a `seen` é reabrir)"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "request.invalid_body"),
    )
)]
pub async fn set_feedback_status(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
    JsonBody(body): JsonBody<FeedbackStatusBody>,
) -> Result<StatusCode, ApiError> {
    found(db::set_status(&state.db, path.id, body.status).await?)
}

#[utoipa::path(
    put,
    path = "/admin/feedback/{id}/note",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    request_body = FeedbackNoteBody,
    responses(
        (status = NO_CONTENT, description = "Nota interna gravada (vazia tira)"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "feedback.note_invalid {max}, request.invalid_body"),
    )
)]
pub async fn set_feedback_note(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
    JsonBody(body): JsonBody<FeedbackNoteBody>,
) -> Result<StatusCode, ApiError> {
    let note = clean_long_text(
        body.note.as_deref().unwrap_or_default(),
        MAX_NOTE,
        "feedback.note_invalid",
    )?;
    let note = (!note.is_empty()).then_some(note.as_str());
    found(db::set_note(&state.db, path.id, note).await?)
}

#[utoipa::path(
    post,
    path = "/admin/feedback/{id}/seen",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    responses(
        (status = NO_CONTENT, description = "O novo passa a visto (os outros estados ficam como estão): a página do detalhe chama ao abrir"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
    )
)]
pub async fn mark_feedback_seen(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
) -> Result<StatusCode, ApiError> {
    found(db::mark_seen(&state.db, path.id).await?)
}

#[utoipa::path(
    post,
    path = "/admin/feedback/{id}/assignment",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    responses(
        (status = OK, body = FeedbackAssignment, description = "O feedback é de quem pediu (também se já era). Dois pedidos no mesmo instante: um ganha, o outro espera e recebe o 409"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
        (status = CONFLICT, body = ErrorBody, description = "feedback.already_assigned {name} (outra pessoa assumiu; `name` é o nome exibido dela)"),
    )
)]
pub async fn assign_feedback(
    State(state): State<AppState>,
    SuperAdmin(me): SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
) -> Result<Json<FeedbackAssignment>, ApiError> {
    let mut tx = state.db.begin().await?;
    match db::lock_assignee(&mut tx, path.id)
        .await?
        .ok_or(NOT_FOUND)?
    {
        None => db::assign(&mut tx, path.id, me.id).await?,
        Some(other) if other != me.id => {
            let name = db::display_name(&mut tx, other).await?;
            return Err(
                ApiError::conflict("feedback.already_assigned").with_text_param("name", name)
            );
        }
        Some(_) => {}
    }
    tx.commit().await?;
    let assignee = FeedbackPerson {
        user_id: me.id,
        display_name: me.display_name,
        avatar_url: me.avatar_url,
    };
    Ok(Json(FeedbackAssignment { assignee }))
}

#[utoipa::path(
    delete,
    path = "/admin/feedback/{id}/assignment",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    responses(
        (status = NO_CONTENT, description = "Ninguém assume mais o feedback (também se ninguém assumia). Qualquer superadmin libera: quem assumiu pode ter perdido o acesso"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
    )
)]
pub async fn release_feedback(
    State(state): State<AppState>,
    _admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
) -> Result<StatusCode, ApiError> {
    found(db::release(&state.db, path.id).await?)
}

#[utoipa::path(
    delete,
    path = "/admin/feedback/{id}",
    tag = "admin",
    params(("id" = i64, Path, description = "Id do feedback")),
    responses(
        (status = NO_CONTENT, description = "Feedback excluído; as imagens saem do bucket na rotina diária"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.not_found; sem corpo, quem pede não é superadmin"),
    )
)]
pub async fn delete_feedback(
    State(state): State<AppState>,
    admin: SuperAdmin,
    PathParams(path): PathParams<FeedbackPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let deleted = db::delete(&mut tx, path.id).await?;
    if deleted {
        let entry = Entry::by(Action::FeedbackDeleted, admin.0.id).target(Target::new(
            TargetType::Feedback,
            Some(path.id),
            format!("#{}", path.id),
        ));
        audit::record(&mut tx, entry).await?;
    }
    tx.commit().await?;
    found(deleted)
}
