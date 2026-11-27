//! Um evento a gravar, montado por quem age: a ação, quem agiu, o escopo
//! (comunidade e torneio, com o nome do momento), o alvo, `details`,
//! `changes` e, só nos eventos de conta, o IP e o navegador do pedido.

use std::net::IpAddr;

use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use super::{Action, Changes};

/// O maior navegador guardado (o check `audit_events_user_agent`).
const USER_AGENT_MAX: usize = 256;

/// Quem agiu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    /// Uma pessoa, pelo id.
    User(i64),
    /// Uma pessoa que não se sabe quem é (a falha ao entrar numa conta).
    Unknown,
    /// O agendador.
    System,
}

/// `user`: uma pessoa agiu; `system`: o agendador.
#[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    User,
    System,
}

impl Origin {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::System => "system",
        }
    }

    pub(crate) fn from_db(value: &str) -> Self {
        if value == "system" {
            Self::System
        } else {
            Self::User
        }
    }
}

/// O tipo do alvo (o check `audit_events_target_type`).
#[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetType {
    User,
    Tenant,
    Tournament,
    Stage,
    Match,
    Game,
    Team,
    Feedback,
    Scanner,
}

impl TargetType {
    pub const ALL: [Self; 9] = [
        Self::User,
        Self::Tenant,
        Self::Tournament,
        Self::Stage,
        Self::Match,
        Self::Game,
        Self::Team,
        Self::Feedback,
        Self::Scanner,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Tenant => "tenant",
            Self::Tournament => "tournament",
            Self::Stage => "stage",
            Self::Match => "match",
            Self::Game => "game",
            Self::Team => "team",
            Self::Feedback => "feedback",
            Self::Scanner => "scanner",
        }
    }

    pub(crate) fn from_db(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.as_str() == value)
    }
}

/// Sobre o que foi a ação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub kind: TargetType,
    /// Nulo quando o alvo não é linha de tabela (a série, pela chave).
    pub id: Option<i64>,
    /// O nome no momento; nunca o de uma pessoa.
    pub label: Option<String>,
}

impl Target {
    /// Uma pessoa: só o id (o nome é lido na hora).
    pub const fn user(id: i64) -> Self {
        Self {
            kind: TargetType::User,
            id: Some(id),
            label: None,
        }
    }

    /// Qualquer outro alvo, com o nome do momento.
    pub fn new(kind: TargetType, id: Option<i64>, label: impl Into<String>) -> Self {
        Self {
            kind,
            id,
            label: Some(label.into()),
        }
    }
}

/// Um evento a gravar com `record`.
#[derive(Debug, Clone)]
pub struct Entry {
    pub(super) action: Action,
    pub(super) actor: Actor,
    pub(super) tenant: Option<(i64, String)>,
    pub(super) tournament: Option<(i64, String)>,
    pub(super) target: Option<Target>,
    pub(super) details: Map<String, Value>,
    pub(super) changes: Changes,
    pub(super) ip: Option<IpAddr>,
    pub(super) user_agent: Option<String>,
}

impl Entry {
    pub fn new(action: Action, actor: Actor) -> Self {
        Self {
            action,
            actor,
            tenant: None,
            tournament: None,
            target: None,
            details: Map::new(),
            changes: Changes::new(),
            ip: None,
            user_agent: None,
        }
    }

    /// Uma pessoa agiu.
    pub fn by(action: Action, user_id: i64) -> Self {
        Self::new(action, Actor::User(user_id))
    }

    /// O agendador agiu.
    pub fn system(action: Action) -> Self {
        Self::new(action, Actor::System)
    }

    /// A comunidade (o `TenantId::get()`) e o nome dela agora.
    /// `TenantMember::audit` já põe a de quem pede.
    pub fn tenant(mut self, id: i64, name: impl Into<String>) -> Self {
        self.tenant = Some((id, name.into()));
        self
    }

    /// O torneio (o `TournamentId::get()`) e o nome dele agora; pede a
    /// comunidade também.
    pub fn tournament(mut self, id: i64, name: impl Into<String>) -> Self {
        self.tournament = Some((id, name.into()));
        self
    }

    pub fn target(mut self, target: Target) -> Self {
        self.target = Some(target);
        self
    }

    /// Um campo de `details` (método de login, papel novo, provedor...).
    pub fn detail(mut self, key: &str, value: impl Serialize) -> Self {
        let value = serde_json::to_value(value).expect("o detalhe vira JSON");
        self.details.insert(key.to_owned(), value);
        self
    }

    pub fn changes(mut self, changes: Changes) -> Self {
        self.changes = changes;
        self
    }

    /// O IP e o navegador do pedido: só nos eventos de conta (o banco
    /// recusa nos outros).
    pub fn request(mut self, ip: Option<IpAddr>, user_agent: Option<String>) -> Self {
        self.ip = ip.map(|ip| ip.to_canonical());
        self.user_agent = user_agent
            .map(|agent| {
                agent
                    .trim()
                    .chars()
                    .take(USER_AGENT_MAX)
                    .collect::<String>()
            })
            .filter(|agent| !agent.is_empty());
        self
    }

    pub fn action(&self) -> Action {
        self.action
    }
}
