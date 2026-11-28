use std::time::Duration;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use chrono::{DateTime, Utc};

use super::{
    context::{self, Page},
    db, send,
    types::{FeedbackSettings, FeedbackUpload, NewFeedback, NewFeedbackUpload, SentFeedback},
    upload,
};
use crate::{
    AppState,
    auth::{AccountAudit, CurrentUser},
    shared::{
        ApiError, ErrorBody, ImageType, JsonBody, Storage,
        text::{clean_long_text, clean_text},
    },
};

/// Tamanho máximo de uma imagem (o mesmo check está na tabela).
pub const MAX_BYTES: u32 = 2 * 1024 * 1024;
/// Imagens por feedback (o banco também confere: posição de 1 a 3).
pub const MAX_IMAGES: usize = 3;
/// Caracteres do título (o mesmo check está na tabela).
pub const MAX_TITLE: usize = 120;
/// Caracteres do texto (o mesmo check está na tabela).
pub const MAX_MESSAGE: usize = 5000;
/// Validade da URL de upload.
const UPLOAD_EXPIRES: Duration = Duration::from_secs(10 * 60);
/// URLs de upload que uma pessoa pede numa hora, usadas ou não: as imagens de
/// cinco feedbacks.
const MAX_UPLOADS_PER_HOUR: i32 = 15;
/// Feedbacks que uma pessoa manda numa janela, em memória (`state.limits`).
const MAX_SENT: u32 = 5;
const SENT_WINDOW: Duration = Duration::from_secs(60 * 60);

const NOT_CONFIGURED: ApiError =
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "feedback.not_configured");

fn storage(state: &AppState) -> Result<&Storage, ApiError> {
    state.storage.as_ref().ok_or(NOT_CONFIGURED)
}

/// O começo da hora de `now`.
fn hour_of(now: DateTime<Utc>) -> DateTime<Utc> {
    let second = now.timestamp();
    DateTime::from_timestamp(second - second.rem_euclid(3600), 0).unwrap_or(now)
}

#[utoipa::path(
    get,
    path = "/feedback/settings",
    tag = "feedback",
    responses(
        (status = OK, body = FeedbackSettings, description = "Se dá para anexar imagens (o bucket está configurado) e os limites. Pública, sem sessão"),
    )
)]
pub async fn get_feedback_settings(State(state): State<AppState>) -> Json<FeedbackSettings> {
    Json(FeedbackSettings {
        images_enabled: state.storage.is_some(),
        max_images: MAX_IMAGES as u8,
        max_bytes: MAX_BYTES,
        max_title: MAX_TITLE as u32,
        max_message: MAX_MESSAGE as u32,
        content_types: ImageType::ALL.to_vec(),
    })
}

#[utoipa::path(
    post,
    path = "/feedback/uploads",
    tag = "feedback",
    request_body = NewFeedbackUpload,
    responses(
        (status = CREATED, body = FeedbackUpload, description = "URL para o navegador mandar a imagem direto ao bucket (PUT com o Content-Type dado, `If-None-Match: *` e exatamente `size` bytes, uma vez, em 10 minutos); depois, o `id` vai em `images` no `POST /feedback`"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "feedback.size_invalid {max} (bytes), request.invalid_body"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "feedback.too_many_uploads {max} (uploads pedidos nesta hora, usados ou não), feedback.too_many {minutes, max} (o envio do feedback já seria recusado)"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "feedback.not_configured (a API está sem o bucket)"),
    )
)]
pub async fn create_feedback_upload(
    State(state): State<AppState>,
    user: CurrentUser,
    JsonBody(body): JsonBody<NewFeedbackUpload>,
) -> Result<(StatusCode, Json<FeedbackUpload>), ApiError> {
    let storage = storage(&state)?;
    if !(1..=MAX_BYTES).contains(&body.size) {
        return Err(
            ApiError::invalid("feedback.size_invalid").with_params([("max", i64::from(MAX_BYTES))])
        );
    }
    // O feedback que o limite já recusaria não sobe imagem.
    state
        .limits
        .check(&sent_key(user.id), MAX_SENT)
        .map_err(too_many)?;
    let now = Utc::now();
    let mut tx = state.db.begin().await?;
    if db::count_upload(&mut tx, user.id, hour_of(now)).await? > MAX_UPLOADS_PER_HOUR {
        return Err(
            ApiError::new(StatusCode::TOO_MANY_REQUESTS, "feedback.too_many_uploads")
                .with_params([("max", i64::from(MAX_UPLOADS_PER_HOUR))]),
        );
    }
    let kind = body.content_type;
    let key = upload::new_key(kind);
    let expires_at = now + UPLOAD_EXPIRES;
    let id = db::insert_upload(&mut tx, &key, kind, body.size, user.id, expires_at).await?;
    tx.commit().await?;
    let url = storage.put_url(
        &key,
        kind.mime(),
        body.size.into(),
        None,
        UPLOAD_EXPIRES,
        now,
    );
    Ok((
        StatusCode::CREATED,
        Json(FeedbackUpload {
            id,
            url: url.into(),
            content_type: kind,
            expires_at,
        }),
    ))
}

fn sent_key(user: i64) -> String {
    format!("feedback:user:{user}")
}

fn too_many(wait: Duration) -> ApiError {
    let minutes = i64::try_from(wait.as_secs() / 60 + 1).unwrap_or(i64::MAX);
    ApiError::new(StatusCode::TOO_MANY_REQUESTS, "feedback.too_many")
        .with_params([("minutes", minutes), ("max", i64::from(MAX_SENT))])
}

/// Conta um envio de `user`: passou do teto → 429 `feedback.too_many`
/// `{minutes, max}`.
fn count_sent(state: &AppState, user: i64) -> Result<(), ApiError> {
    let limits = &state.limits;
    limits
        .hit(sent_key(user), MAX_SENT, SENT_WINDOW)
        .map_err(too_many)
}

/// O que vale do corpo, já limpo.
struct Valid {
    title: String,
    /// `None`: sem texto (ausente, nulo ou só espaços).
    message: Option<String>,
    page: Page,
}

/// O título e o texto limpos e a página, ou o 422 do que não vale.
fn validate(body: &NewFeedback) -> Result<Valid, ApiError> {
    let title = clean_text(&body.title, MAX_TITLE, "feedback.title_invalid").map_err(|_| {
        ApiError::invalid("feedback.title_invalid").with_params([("max", MAX_TITLE as i64)])
    })?;
    let message = clean_long_text(
        body.message.as_deref().unwrap_or_default(),
        MAX_MESSAGE,
        "feedback.message_invalid",
    )?;
    let message = (!message.is_empty()).then_some(message);
    let mut ids = body.images.clone();
    ids.sort_unstable();
    ids.dedup();
    if body.images.len() > MAX_IMAGES || ids.len() != body.images.len() {
        return Err(
            ApiError::invalid("feedback.too_many_images").with_params([("max", MAX_IMAGES as i64)])
        );
    }
    let page = context::page(&body.path).ok_or(ApiError::invalid("feedback.path_invalid"))?;
    Ok(Valid {
        title,
        message,
        page,
    })
}

#[utoipa::path(
    post,
    path = "/feedback",
    tag = "feedback",
    request_body = NewFeedback,
    responses(
        (status = CREATED, body = SentFeedback, description = "Feedback gravado, com as imagens (conferidas no bucket) e o contexto: a página, o idioma, o navegador (do cabeçalho), a janela, o tema e, se a página é de uma, a comunidade e o torneio. O limite de envios conta antes de conferir as imagens"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = NOT_FOUND, body = ErrorBody, description = "feedback.upload_not_found (upload de outra pessoa, já usado ou apagado pela rotina)"),
        (status = CONFLICT, body = ErrorBody, description = "feedback.upload_missing (a imagem não chegou ao bucket)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "feedback.title_invalid {max} (vazio, comprido demais ou com quebra de linha), feedback.message_invalid {max}, feedback.too_many_images {max}, feedback.path_invalid, feedback.upload_invalid (chegou outro tipo ou tamanho: o upload é descartado), request.invalid_body"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "feedback.too_many {minutes, max} (feedbacks mandados na última hora)"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "feedback.not_configured (com imagens, a API está sem o bucket)"),
    )
)]
pub async fn send_feedback(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    headers: HeaderMap,
    JsonBody(body): JsonBody<NewFeedback>,
) -> Result<(StatusCode, Json<SentFeedback>), ApiError> {
    let valid = validate(&body)?;
    let bucket = (!body.images.is_empty())
        .then(|| storage(&state))
        .transpose()?;
    count_sent(&state, user.id)?;
    let images = match bucket {
        Some(bucket) => upload::verify(&state.db, bucket, user.id, &body.images).await?,
        None => Vec::new(),
    };
    let agent = send::user_agent(&headers);
    let sending = send::Sending {
        author: user.id,
        title: &valid.title,
        message: valid.message.as_deref(),
        page: &valid.page,
        user_agent: &agent,
        body: &body,
        images: &images,
        from: req.client(),
    };
    let id = send::store(&state.db, &sending).await?;
    Ok((StatusCode::CREATED, Json(SentFeedback { id })))
}
