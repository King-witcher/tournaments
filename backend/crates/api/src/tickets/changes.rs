//! O que os chamados emitem no outbox, na transação de quem muda. Toda
//! mudança recarrega, pelo canal de cada um (`me`), a organização da
//! comunidade (a lista, o chamado aberto e "Esperando você" na home) e quem
//! abriu: o torneio inteiro não recarrega por um chamado que quase ninguém vê.
//! Os avisos (sininho e Web Push; nunca o Discord) vão só a quem precisa
//! agir: o chamado novo, à organização; a mensagem de quem abriu, a quem
//! assumiu ou, sem ninguém, à organização, e a reabertura por quem abriu
//! também; a resposta, o fechamento e a
//! reabertura pela organização, a quem abriu, se ainda é da comunidade.
//! Ninguém é avisado do que ele mesmo fez.

use sqlx::PgConnection;

use super::db;
use crate::{
    notifications::{self, ActionNotice, Resolved},
    outbox::{self, Event, Notice, NoticeKind},
    tenants::{self, TenantId},
    tournaments::Address,
};

/// O chamado que mudou.
pub struct Changed<'a> {
    pub tenant: TenantId,
    pub tournament: &'a Address,
    pub number: i32,
    pub title: &'a str,
    pub author: Option<i64>,
}

/// O que aconteceu, para quem recebe o aviso.
#[derive(Clone, Copy)]
pub enum What {
    Opened,
    AuthorReplied,
    StaffReplied,
    Closed,
    Reopened,
    AuthorReopened,
}

impl Changed<'_> {
    fn path(&self) -> String {
        format!("{}/tickets/{}", self.tournament.path(), self.number)
    }

    fn notice(&self, what: What, player: &str) -> Notice {
        let (tournament, ticket, title, player) = (
            self.tournament.name.clone(),
            self.number,
            self.title.to_owned(),
            player.to_owned(),
        );
        let kind = match what {
            What::Opened => NoticeKind::TicketOpened {
                tournament,
                ticket,
                title,
                player,
            },
            What::AuthorReplied => NoticeKind::TicketAuthorReplied {
                tournament,
                ticket,
                title,
                player,
            },
            What::StaffReplied => NoticeKind::TicketStaffReplied {
                tournament,
                ticket,
                title,
                player,
            },
            What::Closed => NoticeKind::TicketClosed {
                tournament,
                ticket,
                title,
                player,
            },
            What::AuthorReopened => NoticeKind::TicketAuthorReopened {
                tournament,
                ticket,
                title,
                player,
            },
            What::Reopened => NoticeKind::TicketReopened {
                tournament,
                ticket,
                title,
                player,
            },
        };
        Notice {
            kind,
            path: self.path(),
        }
    }
}

/// A organização atendeu o chamado (assumiu, respondeu ou fechou; fechar
/// também vale para quem abriu): os avisos dele para a organização (aberto,
/// mensagem ou reabertura de quem abriu) não esperam mais ninguém.
pub async fn answered(conn: &mut PgConnection, ticket: &Changed<'_>) -> Result<(), sqlx::Error> {
    let resolved = [Resolved::at(ticket.path(), ActionNotice::TICKET)];
    notifications::resolve(conn, &resolved).await
}

/// O chamado mudou: recarrega a organização e quem abriu. `notice`: o aviso
/// do que `actor` (apelido `nickname`) fez, para quem ele vai (sem o próprio
/// `actor`); `assignee`, quem assumiu, recebe sozinho a mensagem de quem
/// abriu.
pub async fn changed(
    conn: &mut PgConnection,
    ticket: &Changed<'_>,
    notice: Option<(What, i64, &str)>,
    assignee: Option<i64>,
) -> Result<(), sqlx::Error> {
    let staff = tenants::staff(conn, ticket.tenant).await?;
    // Quem abriu e saiu da comunidade não recebe aviso nem recarga.
    let author = match ticket.author {
        Some(user) if db::active_member(conn, ticket.tenant, user).await? => Some(user),
        _ => None,
    };
    if let Some((what, actor, nickname)) = notice {
        let to: Vec<i64> = match what {
            What::Opened => staff.clone(),
            What::AuthorReplied | What::AuthorReopened => {
                assignee.map_or_else(|| staff.clone(), |a| vec![a])
            }
            What::StaffReplied | What::Closed | What::Reopened => author.into_iter().collect(),
        };
        let to = to.into_iter().filter(|u| *u != actor);
        outbox::emit(conn, Event::notice(to, ticket.notice(what, nickname))).await?;
    }
    let everyone = staff.into_iter().chain(author);
    outbox::emit(conn, Event::me(everyone)).await
}
