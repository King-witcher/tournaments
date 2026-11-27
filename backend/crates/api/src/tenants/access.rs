use std::marker::PhantomData;

use axum::{
    extract::{FromRequestParts, RawPathParams},
    http::request::Parts,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;

use super::db;
use crate::{AppState, audit, auth::CurrentUser, shared::ApiError};

/// Id interno de um tenant. Fora da criação, só sai do banco pelo extractor
/// `TenantMember`, então quem recebe um `TenantId` já passou pela checagem de
/// participação. A exceção é o agendador do tempo real, que age pelo sistema
/// nos torneios com algo vencido. Toda query de dado de tenant filtra por ele.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TenantId(i64);

impl TenantId {
    pub(crate) const fn new(id: i64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

/// Papel no tenant. A ordem das variantes é a hierarquia (`Player < Owner`).
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Player,
    Organizer,
    Owner,
}

impl Role {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Organizer => "organizer",
            Self::Owner => "owner",
        }
    }

    /// Lê a coluna `tenant_members.role` (garantida pelo check da tabela).
    pub(crate) fn from_db(value: &str) -> Result<Self, ApiError> {
        match value {
            "player" => Ok(Self::Player),
            "organizer" => Ok(Self::Organizer),
            "owner" => Ok(Self::Owner),
            other => {
                tracing::error!(role = other, "papel desconhecido no banco");
                Err(ApiError::internal())
            }
        }
    }
}

/// Papel mínimo exigido por `TenantMember<R>`.
pub trait MinRole: Send + Sync {
    const ROLE: Role;
}

/// Qualquer membro.
pub struct Player;
/// Organizer ou owner.
pub struct Organizer;
/// Só o owner.
pub struct Owner;

impl MinRole for Player {
    const ROLE: Role = Role::Player;
}
impl MinRole for Organizer {
    const ROLE: Role = Role::Organizer;
}
impl MinRole for Owner {
    const ROLE: Role = Role::Owner;
}

/// Usuário logado que é membro do tenant do `{slug}` da rota, com papel de
/// pelo menos `R`. Use como parâmetro de handler em rotas `/tenants/{slug}/...`:
/// - sem sessão: 401 `auth.unauthenticated`;
/// - tenant inexistente ou usuário de fora: 404 `tenant.not_found` (não revela
///   se o tenant existe);
/// - papel abaixo de `R`: 403 `tenant.forbidden`;
/// - tenant com a exclusão agendada, em método que não é de leitura: 409
///   `tenant.deletion_scheduled` (até a exclusão, a comunidade é só leitura;
///   a rota que vale mesmo assim recebe `DuringDeletion`).
pub struct TenantMember<R = Player> {
    pub tenant: TenantId,
    pub slug: String,
    pub name: String,
    /// A descrição (nulo: sem descrição).
    pub description: Option<String>,
    pub user: CurrentUser,
    pub role: Role,
    pub nickname: String,
    /// Quando a comunidade vai ser excluída (nulo: nenhuma exclusão agendada).
    pub deletion_scheduled_for: Option<DateTime<Utc>>,
    /// O objeto do logo no bucket público (nulo: sem logo).
    pub logo_key: Option<String>,
    /// O objeto da capa no bucket público (nulo: sem capa).
    pub cover_key: Option<String>,
    min_role: PhantomData<R>,
}

/// `TenantMember` que passa também na comunidade com a exclusão agendada, em
/// qualquer método: só para o que a exclusão não impede (cancelá-la, sair).
pub struct DuringDeletion<R = Player>(pub TenantMember<R>);

/// O usuário logado e todas as participações ativas dele, na ordem em que
/// entrou, para as rotas de quem vê que juntam as comunidades
/// (`/me/tournaments`): o `TenantId` continua saindo só de uma participação
/// conferida no banco. A conta e as participações saem de uma query só (a
/// sessão, do Redis, como em `CurrentUser`); sem sessão válida ou sem a
/// conta, 401 `auth.unauthenticated`.
pub struct Memberships {
    pub user: CurrentUser,
    pub members: Vec<TenantMember>,
}

impl FromRequestParts<AppState> for Memberships {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user_id = CurrentUser::session_owner(parts, state).await?;
        let (user, memberships) = db::user_and_memberships(&state.db, user_id)
            .await?
            .ok_or(ApiError::unauthenticated())?;
        let members = memberships
            .into_iter()
            .map(|m| TenantMember {
                tenant: m.tenant,
                slug: m.slug,
                name: m.name,
                description: m.description,
                user: user.clone(),
                role: m.role,
                nickname: m.nickname,
                deletion_scheduled_for: m.deletion_scheduled_for,
                logo_key: m.logo_key,
                cover_key: m.cover_key,
                min_role: PhantomData,
            })
            .collect();
        Ok(Self { user, members })
    }
}

impl<R: MinRole> FromRequestParts<AppState> for TenantMember<R> {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let member = Self::from_path(parts, state).await?;
        // Só leitura até a exclusão: vale para toda rota de escrita de todos
        // os domínios, sem elas precisarem conferir.
        if member.deletion_scheduled_for.is_some() && !parts.method.is_safe() {
            return Err(ApiError::conflict("tenant.deletion_scheduled"));
        }
        Ok(member)
    }
}

impl<R: MinRole> FromRequestParts<AppState> for DuringDeletion<R> {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        TenantMember::from_path(parts, state).await.map(Self)
    }
}

impl<R> TenantMember<R> {
    /// Um evento do registro de auditoria feito por quem pede, no escopo da
    /// comunidade (o nome dela agora); grave com `audit::record`.
    pub fn audit(&self, action: audit::Action) -> audit::Entry {
        audit::Entry::by(action, self.user.id).tenant(self.tenant.get(), &self.name)
    }
}

impl<R: MinRole> TenantMember<R> {
    /// O membro do tenant do `{slug}` da rota, sem olhar a exclusão agendada.
    /// A conta e a participação saem de uma query só.
    async fn from_path(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let user_id = CurrentUser::session_owner(parts, state).await?;
        let params = RawPathParams::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::internal())?;
        let Some((_, slug)) = params.iter().find(|(key, _)| *key == "slug") else {
            tracing::error!("TenantMember usado em rota sem {{slug}}");
            return Err(ApiError::internal());
        };
        let (user, membership) = db::user_and_membership(&state.db, slug, user_id)
            .await?
            .ok_or(ApiError::unauthenticated())?;
        Self::checked(user, membership)
    }
}

impl<R: MinRole> TenantMember<R> {
    /// `user` como membro do tenant `slug`, com as mesmas checagens e erros do
    /// extractor: para quem confere o acesso fora de uma rota
    /// `/tenants/{slug}/...` (a assinatura do WebSocket).
    pub async fn of(db: &PgPool, user: CurrentUser, slug: &str) -> Result<Self, ApiError> {
        let membership = db::membership(db, slug, user.id).await?;
        Self::checked(user, membership)
    }

    /// 404 `tenant.not_found` sem a participação, 403 `tenant.forbidden` com
    /// papel abaixo de `R`.
    fn checked(user: CurrentUser, membership: Option<db::Membership>) -> Result<Self, ApiError> {
        let m = membership.ok_or(ApiError::not_found("tenant.not_found"))?;
        if m.role < R::ROLE {
            return Err(ApiError::forbidden("tenant.forbidden"));
        }
        Ok(Self {
            tenant: m.tenant,
            slug: m.slug,
            name: m.name,
            description: m.description,
            user,
            role: m.role,
            nickname: m.nickname,
            deletion_scheduled_for: m.deletion_scheduled_for,
            logo_key: m.logo_key,
            cover_key: m.cover_key,
            min_role: PhantomData,
        })
    }
}
