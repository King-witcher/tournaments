//! O envio do feedback, depois de validado e conferido: o contexto que a API
//! lê por conta própria (o user agent do cabeçalho, a janela dentro da faixa
//! da tabela, a comunidade e o torneio do caminho) e a gravação do feedback
//! com as imagens, numa transação (com quem as enviou, de onde, no rastro).

use axum::http::{HeaderMap, header::USER_AGENT};
use sqlx::PgPool;

use super::{
    context::Page,
    db::{self, PendingImage},
    types::NewFeedback,
};
use crate::{
    audit::{self, UploadKind},
    shared::ApiError,
};

/// Caracteres do user agent guardados (o mesmo check está na tabela).
const MAX_USER_AGENT: usize = 500;

/// O user agent do pedido, sem caractere de controle e cortado.
pub fn user_agent(headers: &HeaderMap) -> String {
    let raw = headers
        .get(USER_AGENT)
        .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
        .unwrap_or_default();
    raw.chars()
        .filter(|c| !c.is_control())
        .take(MAX_USER_AGENT)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Um lado da janela: fora da faixa da tabela, sem.
fn side(value: Option<u32>) -> Option<i32> {
    value
        .and_then(|v| i32::try_from(v).ok())
        .filter(|v| (1..=100_000).contains(v))
}

/// O que vai para o banco, já limpo.
pub struct Sending<'a> {
    pub author: i64,
    pub title: &'a str,
    pub message: Option<&'a str>,
    pub page: &'a Page,
    pub user_agent: &'a str,
    pub body: &'a NewFeedback,
    /// As imagens, já conferidas no bucket, na ordem.
    pub images: &'a [PendingImage],
    /// De onde veio o pedido, para o rastro das imagens.
    pub from: audit::Client<'a>,
}

/// Grava o feedback e anexa as imagens (já conferidas no bucket), com quem as
/// enviou e de onde no rastro (`audit::record_uploads`), numa
/// transação. 404 `feedback.upload_not_found` se uma delas sumiu no meio
/// (a rotina diária, outra aba).
pub async fn store(db: &PgPool, s: &Sending<'_>) -> Result<i64, ApiError> {
    let mut tx = db.begin().await?;
    let page = s.page;
    let (tenant, tournament) =
        db::resolve_place(&mut tx, page.tenant.as_deref(), page.tournament.as_deref()).await?;
    let row = db::NewRow {
        author: s.author,
        title: s.title,
        message: s.message,
        path: &page.path,
        locale: s.body.locale,
        user_agent: s.user_agent,
        viewport: (side(s.body.viewport_width), side(s.body.viewport_height)),
        theme: s.body.theme,
        tenant,
        tournament,
    };
    let id = db::insert(&mut tx, &row).await?;
    let ids: Vec<i64> = s.images.iter().map(|i| i.id).collect();
    if db::attach_images(&mut tx, id, s.author, &ids).await? != ids.len() as u64 {
        return Err(ApiError::not_found("feedback.upload_not_found"));
    }
    let uploads: Vec<audit::Upload> = s
        .images
        .iter()
        .map(|i| audit::Upload {
            user_id: s.author,
            kind: UploadKind::Feedback,
            object_key: &i.object_key,
            content_type: i.content_type.mime(),
            size: i.size,
            tenant,
            tournament,
        })
        .collect();
    audit::record_uploads(&mut tx, s.from, &uploads).await?;
    tx.commit().await?;
    Ok(id)
}
