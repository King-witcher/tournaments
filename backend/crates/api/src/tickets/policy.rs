//! Quem vê e o que cada um faz num chamado. Vê o autor e a organização
//! (organizer e owner ativos); mais ninguém, nem quem é citado nele. Com o
//! chamado aberto, os dois lados escrevem; fechar e reabrir, o autor e a
//! organização; assumir, a organização, com ninguém assumido; liberar, quem
//! assumiu.

use super::types::{TicketActions, TicketStatus};
use crate::tenants::{Role, TenantMember};

/// Quem age: a pessoa e se é da organização.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub user_id: i64,
    pub staff: bool,
}

/// O que importa do chamado para decidir.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub author: Option<i64>,
    pub status: TicketStatus,
    /// Quem assumiu, se ainda é da organização.
    pub assignee: Option<i64>,
}

impl Actor {
    pub fn of<R>(member: &TenantMember<R>) -> Self {
        Self {
            user_id: member.user.id,
            staff: member.role >= Role::Organizer,
        }
    }

    pub fn is_author(self, state: &State) -> bool {
        state.author == Some(self.user_id)
    }

    /// Vê o chamado (e as imagens dele).
    pub fn sees(self, state: &State) -> bool {
        self.staff || self.is_author(state)
    }

    /// O que dá para fazer agora, para quem `sees`.
    pub fn actions(self, state: &State) -> TicketActions {
        let open = state.status == TicketStatus::Open;
        TicketActions {
            reply: open,
            assign: open && self.staff && state.assignee.is_none(),
            release: open && state.assignee == Some(self.user_id),
            close: open,
            reopen: !open,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANA: Actor = Actor {
        user_id: 1,
        staff: true,
    };
    const BIA: Actor = Actor {
        user_id: 2,
        staff: false,
    };
    const CAU: Actor = Actor {
        user_id: 3,
        staff: false,
    };

    fn state(status: TicketStatus, assignee: Option<i64>) -> State {
        State {
            author: Some(BIA.user_id),
            status,
            assignee,
        }
    }

    #[test]
    fn only_the_author_and_the_organization_see_it() {
        let open = state(TicketStatus::Open, None);
        assert!(ANA.sees(&open));
        assert!(BIA.sees(&open));
        assert!(!CAU.sees(&open));
        let orphan = State {
            author: None,
            ..open
        };
        assert!(!BIA.sees(&orphan));
    }

    #[test]
    fn what_each_one_does() {
        let open = state(TicketStatus::Open, None);
        let a = ANA.actions(&open);
        assert!(a.reply && a.assign && !a.release && a.close && !a.reopen);
        let b = BIA.actions(&open);
        assert!(b.reply && !b.assign && !b.release && b.close);

        let taken = state(TicketStatus::Open, Some(ANA.user_id));
        let a = ANA.actions(&taken);
        assert!(!a.assign && a.release);
        let other = Actor {
            user_id: 9,
            staff: true,
        }
        .actions(&taken);
        assert!(!other.assign && !other.release && other.reply);

        let closed = state(TicketStatus::Closed, Some(ANA.user_id));
        let a = ANA.actions(&closed);
        assert!(!a.reply && !a.assign && !a.release && !a.close && a.reopen);
        assert!(BIA.actions(&closed).reopen);
    }
}
