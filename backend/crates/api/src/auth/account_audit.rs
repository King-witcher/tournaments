//! De onde veio o pedido (o IP e o navegador): no registro de auditoria da
//! conta (`account.*`, os únicos eventos que os guardam), com o evento sobre a
//! própria conta, e no rastro dos uploads (`client`). O alvo do evento é
//! sempre a conta; quem agiu é ela, menos na falha ao entrar, em que não se
//! sabe quem tentou.

use std::{convert::Infallible, net::IpAddr};

use axum::{extract::FromRequestParts, http::request::Parts};

use super::session::user_agent;
use crate::{
    audit::{self, Action, Actor, Entry, Target},
    shared::ClientIp,
};

/// De onde veio o pedido, para os eventos de conta.
pub struct AccountAudit {
    pub ip: Option<IpAddr>,
    /// O navegador, já cortado no tamanho da sessão.
    pub user_agent: Option<String>,
}

impl<S: Send + Sync> FromRequestParts<S> for AccountAudit {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ClientIp(ip) = ClientIp::from_request_parts(parts, state).await?;
        Ok(Self {
            ip,
            user_agent: user_agent(&parts.headers),
        })
    }
}

impl AccountAudit {
    /// A conta `user_id` fez `action` sobre si mesma, deste pedido.
    pub fn event(&self, action: Action, user_id: i64) -> Entry {
        self.on(Entry::by(action, user_id), user_id)
    }

    /// Alguém, que não se sabe quem é, errou a senha da conta `user_id`.
    pub fn sign_in_failed(&self, user_id: i64) -> Entry {
        let entry = Entry::new(Action::AccountSignInFailed, Actor::Unknown);
        self.on(entry, user_id).detail("method", "password")
    }

    /// De onde veio o pedido, para o rastro dos uploads
    /// (`audit::record_uploads`).
    pub fn client(&self) -> audit::Client<'_> {
        audit::Client {
            ip: self.ip,
            user_agent: self.user_agent.as_deref(),
        }
    }

    fn on(&self, entry: Entry, user_id: i64) -> Entry {
        entry
            .target(Target::user(user_id))
            .request(self.ip, self.user_agent.clone())
    }
}
