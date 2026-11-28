use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::request::Parts,
};
use axum_extra::extract::CookieJar;
use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use super::{avatar::resolve_avatar, db};
use crate::{
    AppState,
    shared::{ApiError, token::hash_token},
};

/// Usuário logado. Use como parâmetro de handler para exigir login:
/// sem sessão válida a rota responde 401 `auth.unauthenticated`.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub display_name: String,
    /// O avatar que as telas mostram: a foto enviada ou, sem ela, o do
    /// Discord.
    pub avatar_url: Option<String>,
    /// Só a foto enviada (`/me/avatar`); nula sem ela, mesmo com o avatar do
    /// Discord.
    pub photo_url: Option<String>,
    pub locale: String,
    /// Vê a área de administração do site (`/admin`): o link no painel da
    /// pessoa só aparece para ela. Só muda por SQL.
    pub is_superadmin: bool,
    /// Um superadmin vendo o site como esta conta (o aviso com "Voltar");
    /// nulo para a própria pessoa. Só o extractor `CurrentUser` preenche: a
    /// conta que vem com a participação (`TenantMember`) não traz.
    pub impersonation: Option<ImpersonationInfo>,
}

/// A personificação da sessão.
#[derive(Serialize, ToSchema, Debug, Clone, Copy)]
pub struct ImpersonationInfo {
    /// O superadmin (o dono da sessão).
    #[serde(skip)]
    pub by: i64,
    /// `false`: só ver (todo pedido que muda alguma coisa é recusado com
    /// `auth.impersonation_read_only`).
    pub write: bool,
    /// Quando a sessão volta sozinha a ser do superadmin.
    pub expires_at: DateTime<Utc>,
}

/// Uma linha de `users` com o que o `CurrentUser` mostra.
pub struct UserRow {
    pub id: i64,
    pub display_name: String,
    pub avatar_key: Option<String>,
    /// O avatar do Discord.
    pub avatar_url: Option<String>,
    pub locale: String,
    pub is_superadmin: bool,
}

impl CurrentUser {
    /// A conta como o banco a guarda: a foto (`avatar_key`) e o avatar do
    /// Discord (`avatar_url`) viram as duas URLs.
    pub fn from_row(row: UserRow) -> Self {
        let photo_url = resolve_avatar(row.avatar_key);
        Self {
            id: row.id,
            display_name: row.display_name,
            avatar_url: photo_url.clone().or(row.avatar_url),
            photo_url,
            locale: row.locale,
            is_superadmin: row.is_superadmin,
            impersonation: None,
        }
    }

    /// A conta da sessão com este hash: quem ela é vem da memória e o
    /// usuário, do banco. Personificando, a conta personificada; se ela não
    /// existe mais (excluída no meio), o próprio dono. Sessão vencida ou conta
    /// que não existe mais → `None`.
    pub(super) async fn of_session(
        state: &AppState,
        hash: &[u8; 32],
    ) -> Result<Option<Self>, ApiError> {
        let Some(identity) = state.sessions.identity(hash).await? else {
            return Ok(None);
        };
        if let Some(as_user) = identity.impersonation
            && let Some(user) = db::find_user(&state.db, as_user.user_id).await?
        {
            let impersonation = ImpersonationInfo {
                by: identity.owner,
                write: as_user.write,
                expires_at: as_user.until,
            };
            return Ok(Some(Self {
                impersonation: Some(impersonation),
                ..user
            }));
        }
        Ok(db::find_user(&state.db, identity.owner).await?)
    }

    /// O id da conta da sessão do cookie (a personificada, se for o caso),
    /// sem ler o usuário: para quem lê o usuário na mesma query de outra
    /// coisa (`TenantMember`, uma ida ao banco a menos por requisição). Quem
    /// chama confere que a conta existe. 401 `auth.unauthenticated` sem
    /// sessão válida.
    pub async fn session_owner(parts: &Parts, state: &AppState) -> Result<i64, ApiError> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = state
            .auth
            .session_token(&jar)
            .ok_or(ApiError::unauthenticated())?;
        state
            .sessions
            .identity(&hash_token(token))
            .await?
            .map(|identity| identity.user_id())
            .ok_or(ApiError::unauthenticated())
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = state
            .auth
            .session_token(&jar)
            .ok_or(ApiError::unauthenticated())?;

        Self::of_session(state, &hash_token(token))
            .await?
            .ok_or(ApiError::unauthenticated())
    }
}

/// `Option<CurrentUser>`: rota pública que muda a resposta para quem está
/// logado (sem sessão válida, `None`).
impl OptionalFromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Option<Self>, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let Some(token) = state.auth.session_token(&jar) else {
            return Ok(None);
        };
        Self::of_session(state, &hash_token(token)).await
    }
}
