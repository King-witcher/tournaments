//! `SuperAdmin`: a pessoa logada que vê a área de administração do site
//! (`users.is_superadmin`, ligada só por SQL).

use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};

use super::CurrentUser;
use crate::AppState;

/// Use como parâmetro das rotas `/admin/...`. Sem sessão ou sem a marca, 404
/// sem corpo, a mesma resposta de uma rota que não existe: a área não se
/// revela. Falha ao ler a sessão sai como `ApiError` (500 com o código).
///
/// A sessão personificando outra conta também recebe 404: a administração
/// fecha até o superadmin voltar à própria conta, e nada feito "como" alguém
/// usa o poder dele (nem a conta personificada, que nunca é superadmin).
pub struct SuperAdmin(pub CurrentUser);

impl FromRequestParts<AppState> for SuperAdmin {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user =
            <CurrentUser as OptionalFromRequestParts<AppState>>::from_request_parts(parts, state)
                .await
                .map_err(IntoResponse::into_response)?;
        match user {
            Some(user) if user.is_superadmin && user.impersonation.is_none() => Ok(Self(user)),
            _ => Err(StatusCode::NOT_FOUND.into_response()),
        }
    }
}
