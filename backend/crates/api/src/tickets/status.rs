//! O estado do chamado: assumir e liberar (a organização), fechar e reabrir
//! (quem abriu e a organização). Cada um trava o chamado e muda só se ainda
//! faz sentido; assumir é condicional no banco (`db::assign`), então de dois
//! organizadores ao mesmo tempo um assume e o outro recebe quem chegou antes.

use super::{
    changes::{self, Changed, What},
    db::{self, Locked},
    handlers::{MAX_OPEN_PER_PERSON, NOT_FOUND},
    policy::{Actor, State},
    types::{TicketPath, TicketStatus},
};
use crate::{
    AppState,
    shared::ApiError,
    tenants::{TenantId, TenantMember},
    tournaments::{Address, find_visible},
};

impl Locked {
    pub fn state(&self) -> State {
        State {
            author: self.author_id,
            status: self.status,
            assignee: self.assignee_id,
        }
    }

    pub fn is_open(&self) -> bool {
        self.status == TicketStatus::Open
    }

    pub fn changed<'a>(&'a self, tenant: TenantId, tournament: &'a Address) -> Changed<'a> {
        Changed {
            tenant,
            tournament,
            number: self.number,
            title: &self.title,
            author: self.author_id,
        }
    }
}

/// Assume o chamado. Erros: 404 `ticket.not_found`, 409 `ticket.closed` e
/// `ticket.already_assigned` `{name}` (outra pessoa assumiu antes).
pub async fn assign<R>(
    state: &AppState,
    member: &TenantMember<R>,
    path: &TicketPath,
) -> Result<(), ApiError> {
    let mut tx = state.db.begin().await?;
    let t = find_visible(&mut tx, member, &path.tournament).await?;
    let ticket = db::lock(&mut tx, member.tenant, t.id, path.ticket)
        .await?
        .ok_or(NOT_FOUND)?;
    if !ticket.is_open() {
        return Err(ApiError::conflict("ticket.closed"));
    }
    if ticket.assignee_id == Some(member.user.id) {
        return Ok(());
    }
    if !db::assign(&mut tx, ticket.id, member.user.id).await? {
        let name = db::assignee_nickname(&mut tx, ticket.id).await?;
        return Err(ApiError::conflict("ticket.already_assigned")
            .with_text_param("name", name.unwrap_or_default()));
    }
    let address = t.address();
    let changed = ticket.changed(member.tenant, &address);
    changes::answered(&mut tx, &changed).await?;
    changes::changed(&mut tx, &changed, None, None).await?;
    tx.commit().await?;
    Ok(())
}

/// Libera o chamado de quem pede. Erros: 404 `ticket.not_found`, 403
/// `ticket.not_assignee`, 409 `ticket.closed`.
pub async fn release<R>(
    state: &AppState,
    member: &TenantMember<R>,
    path: &TicketPath,
) -> Result<(), ApiError> {
    let mut tx = state.db.begin().await?;
    let t = find_visible(&mut tx, member, &path.tournament).await?;
    let ticket = db::lock(&mut tx, member.tenant, t.id, path.ticket)
        .await?
        .ok_or(NOT_FOUND)?;
    if !ticket.is_open() {
        return Err(ApiError::conflict("ticket.closed"));
    }
    if ticket.assignee_id != Some(member.user.id) {
        return Err(ApiError::forbidden("ticket.not_assignee"));
    }
    db::release(&mut tx, ticket.id).await?;
    let address = t.address();
    changes::changed(
        &mut tx,
        &ticket.changed(member.tenant, &address),
        None,
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Fecha (`open` falso) ou reabre o chamado; no estado pedido, nada muda.
/// Pela organização, quem abriu é avisado; reaberto por quem abriu, quem
/// assumiu (ou a organização). Erros: 404 `ticket.not_found`
/// (também o de outra pessoa), 409 `ticket.too_many_open` `{max}` (quem abriu
/// reabre com o máximo já aberto).
pub async fn set_open(
    state: &AppState,
    member: &TenantMember,
    path: &TicketPath,
    open: bool,
) -> Result<(), ApiError> {
    let actor = Actor::of(member);
    let mut tx = state.db.begin().await?;
    let t = find_visible(&mut tx, member, &path.tournament).await?;
    let ticket = db::lock(&mut tx, member.tenant, t.id, path.ticket)
        .await?
        .filter(|k| actor.sees(&k.state()))
        .ok_or(NOT_FOUND)?;
    if ticket.is_open() == open {
        return Ok(());
    }
    let by_author = actor.is_author(&ticket.state());
    if open {
        if !actor.staff {
            db::lock_person(&mut tx, member.tenant, actor.user_id).await?;
            if db::open_by(&mut tx, t.id, actor.user_id).await? >= MAX_OPEN_PER_PERSON {
                return Err(ApiError::conflict("ticket.too_many_open")
                    .with_params([("max", MAX_OPEN_PER_PERSON)]));
            }
        }
        db::reopen(&mut tx, ticket.id, by_author).await?;
    } else {
        db::close(&mut tx, ticket.id, actor.user_id).await?;
    }
    // Quem abriu reabre: avisa quem assumiu (ou a organização). A organização
    // fecha ou reabre: avisa quem abriu. Quem abriu fechando não avisa.
    let what = match (open, by_author) {
        (true, true) => Some(What::AuthorReopened),
        (true, false) => Some(What::Reopened),
        (false, false) => Some(What::Closed),
        (false, true) => None,
    };
    let notice = what.map(|what| (what, actor.user_id, member.nickname.as_str()));
    let address = t.address();
    let changed = ticket.changed(member.tenant, &address);
    if !open {
        changes::answered(&mut tx, &changed).await?;
    }
    changes::changed(&mut tx, &changed, notice, ticket.assignee_id).await?;
    tx.commit().await?;
    Ok(())
}
