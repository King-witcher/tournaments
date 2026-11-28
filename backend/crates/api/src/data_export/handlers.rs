use std::time::Duration;

use axum::{
    extract::State,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use chrono::Utc;

use super::{db, file, types::DataExport};
use crate::{
    AppState,
    audit::{self, Action},
    auth::{self, AccountAudit, CurrentUser},
    shared::{ApiError, ErrorBody, Locale},
};

/// Cópias por conta na janela, em memória (`state.limits`): cada uma lê o
/// banco inteiro da pessoa.
const EXPORTS_PER_WINDOW: u32 = 5;
const EXPORT_WINDOW: Duration = Duration::from_secs(60 * 60);

#[utoipa::path(
    get,
    path = "/me/export",
    tag = "data_export",
    responses(
        (status = OK, body = DataExport, content_type = "application/json",
         headers(("content-disposition" = String, description = "attachment; filename=\"telefrag-dados-<dia em UTC>.json\" (dados, datos ou data, no idioma da conta)")),
         description = "A cópia de tudo o que o banco guarda sobre a conta, como arquivo para baixar (JSON indentado). Vai ao registro como `account.data_exported`"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "data_export.rate_limited {minutes} (5 por hora por conta)"),
    )
)]
pub async fn export_my_data(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    jar: CookieJar,
) -> Result<Response, ApiError> {
    let key = format!("data_export:{}", user.id);
    if let Err(wait) = state.limits.hit(key, EXPORTS_PER_WINDOW, EXPORT_WINDOW) {
        let minutes = i64::try_from(wait.as_secs() / 60 + 1).unwrap_or(i64::MAX);
        return Err(
            ApiError::new(StatusCode::TOO_MANY_REQUESTS, "data_export.rate_limited")
                .with_params([("minutes", minutes)]),
        );
    }
    let now = Utc::now();
    let mut tx = state.db.begin().await?;
    db::snapshot(&mut tx).await?;
    // Gravado antes de ler: o próprio pedido sai no arquivo.
    let entry = req.event(Action::AccountDataExported, user.id);
    audit::record(&mut tx, entry).await?;
    let data = db::collect(&mut tx, user.id, &state.auth.web_origin).await?;
    tx.commit().await?;

    let locale = Locale::from_db(&user.locale)?;
    let sessions = auth::open_sessions(&state, user.id, &jar);
    let export = file::assemble(data, sessions, state.storage.as_ref(), locale, now);
    let body = serde_json::to_vec_pretty(&export).map_err(|e| {
        tracing::error!(error = %e, "cópia dos dados");
        ApiError::internal()
    })?;
    let disposition = format!("attachment; filename=\"{}\"", file::file_name(locale, now));
    let headers = [
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        ),
        (
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&disposition).map_err(|_| ApiError::internal())?,
        ),
        (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
    ];
    Ok((headers, body).into_response())
}
