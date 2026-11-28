use std::time::Duration;

use axum::{
    extract::State,
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    response::{IntoResponse, Response},
};
use axum_extra::extract::CookieJar;
use chrono::Utc;

use super::{
    archive,
    db::{self, Collected},
    running::Busy,
};
use crate::{
    AppState,
    audit::{self, Action},
    auth::{self, AccountAudit, CurrentUser},
    shared::{ApiError, ErrorBody, Locale},
};

/// Cópias por conta na janela, em memória (`state.limits`): cada uma lê o
/// banco inteiro da pessoa e as imagens dela no bucket.
const EXPORTS_PER_WINDOW: u32 = 5;
const EXPORT_WINDOW: Duration = Duration::from_secs(60 * 60);

#[utoipa::path(
    get,
    path = "/me/export",
    tag = "data_export",
    responses(
        (status = OK, body = Vec<u8>, content_type = "application/zip",
         headers(("content-disposition" = String, description = "attachment; filename=\"telefrag-meus-dados-<dia em UTC>.zip\" (meus-dados, mis-datos ou my-data, no idioma da conta)")),
         description = "A cópia de tudo o que o banco guarda sobre a conta, como um ZIP para baixar, no idioma da conta: LEIA-ME, conta, uma planilha CSV por assunto, as imagens que a pessoa enviou e os mesmos dados em JSON. Enviado em fluxo; se a montagem falha no meio, a conexão cai. Vai ao registro como `account.data_exported`"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "request.cross_origin (o pedido veio de uma página de outro site)"),
        (status = CONFLICT, body = ErrorBody, description = "data_export.in_progress (a conta já tem uma cópia sendo montada)"),
        (status = TOO_MANY_REQUESTS, body = ErrorBody, description = "data_export.rate_limited {minutes} (5 por hora por conta)"),
        (status = SERVICE_UNAVAILABLE, body = ErrorBody, description = "data_export.busy (duas cópias já estão sendo montadas no site)"),
    )
)]
pub async fn export_my_data(
    State(state): State<AppState>,
    user: CurrentUser,
    req: AccountAudit,
    jar: CookieJar,
    method: Method,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    // O axum atende o HEAD com o handler do GET: sem isto, um HEAD gastaria
    // uma das cópias da hora e leria o banco para não entregar nada.
    if method != Method::GET {
        return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
    }
    if from_another_site(&headers) {
        return Err(ApiError::forbidden("request.cross_origin"));
    }
    let locale = Locale::from_db(&user.locale)?;
    // A vaga antes do limite: quem não entrou não gasta um dos 5 da hora.
    let slot = state
        .data_exports
        .start(user.id)
        .map_err(|busy| match busy {
            Busy::Site => ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "data_export.busy"),
            Busy::Account => ApiError::conflict("data_export.in_progress"),
        })?;
    let key = format!("data_export:{}", user.id);
    if let Err(wait) = state.limits.hit(key, EXPORTS_PER_WINDOW, EXPORT_WINDOW) {
        let minutes = i64::try_from(wait.as_secs() / 60 + 1).unwrap_or(i64::MAX);
        return Err(
            ApiError::new(StatusCode::TOO_MANY_REQUESTS, "data_export.rate_limited")
                .with_params([("minutes", minutes)]),
        );
    }
    let now = Utc::now();
    let data = read(&state, req, user.id).await?;
    let disposition = format!(
        "attachment; filename=\"{}\"",
        archive::zip_name(locale, now)
    );
    let headers = [
        (
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/zip"),
        ),
        (
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&disposition).map_err(|_| ApiError::internal())?,
        ),
        (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
    ];
    let job = archive::Job {
        data,
        sessions: auth::open_sessions(&state, user.id, &jar),
        locale,
        now,
        private: state.storage.clone(),
        public: state.public_storage.clone(),
        limits: archive::LIMITS,
    };
    Ok((headers, archive::stream(job, slot)).into_response())
}

/// O pedido veio de uma página de outro site (o navegador diz em
/// `Sec-Fetch-Site`). A rota é um GET que custa caro e deixa registro, e o
/// cookie `SameSite=Lax` vai junto numa navegação: sem isto, um link em
/// qualquer página faria o navegador de quem está logado pedir a cópia
/// (gastando o limite da hora dele e uma das vagas do site). O front, que é
/// do mesmo site, e quem não é navegador (sem o cabeçalho) passam.
fn from_another_site(headers: &HeaderMap) -> bool {
    headers
        .get("sec-fetch-site")
        .is_some_and(|site| site == "cross-site")
}

/// Lê tudo da conta numa transação, com o registro do pedido gravado antes:
/// o próprio pedido sai no arquivo. A conexão volta ao pool aqui, antes de a
/// primeira imagem ser lida do bucket.
async fn read(state: &AppState, req: AccountAudit, user: i64) -> Result<Collected, ApiError> {
    let mut tx = state.db.begin().await?;
    db::snapshot(&mut tx).await?;
    let entry = req.event(Action::AccountDataExported, user);
    audit::record(&mut tx, entry).await?;
    let data = db::collect(&mut tx, user, &state.auth.web_origin).await?;
    tx.commit().await?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_of_another_site_is_refused() {
        let with = |value: &'static str| {
            let mut headers = HeaderMap::new();
            headers.insert("sec-fetch-site", HeaderValue::from_static(value));
            headers
        };
        assert!(from_another_site(&with("cross-site")));
        for site in ["same-origin", "same-site", "none"] {
            assert!(!from_another_site(&with(site)), "{site}");
        }
        assert!(!from_another_site(&HeaderMap::new()));
    }
}
