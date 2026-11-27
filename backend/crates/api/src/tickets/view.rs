//! Chamados gravados → resposta da API, com a URL de leitura assinada de cada
//! imagem e o que quem vê pode fazer.

use chrono::{DateTime, Utc};

use super::{
    db::{ImageRow, MessageRow, TicketRow},
    policy::{Actor, State},
    types::{Ticket, TicketImage, TicketMessage, TicketPerson, TicketSeries, TicketSummary},
};
use crate::{matches::MatchKey, shared::Storage};

fn person(id: Option<i64>, nickname: Option<String>) -> Option<TicketPerson> {
    id.zip(nickname)
        .map(|(user_id, nickname)| TicketPerson { user_id, nickname })
}

pub fn state(row: &TicketRow) -> State {
    State {
        author: row.author_id,
        status: row.status,
        assignee: row.assignee_id,
    }
}

pub fn summary(row: TicketRow, viewer: i64) -> TicketSummary {
    TicketSummary {
        number: row.number,
        title: row.title,
        status: row.status,
        mine: row.author_id == Some(viewer),
        author: person(row.author_id, row.author_nickname),
        assignee: person(row.assignee_id, row.assignee_nickname),
        created_at: row.created_at,
        last_message_at: row.last_message_at,
        last_message_by_author: row.last_message_by_author,
    }
}

/// O chamado inteiro, para quem o vê (`actor.sees`). Sem o bucket, as
/// mensagens vão sem as imagens.
pub fn detail(
    row: TicketRow,
    messages: Vec<MessageRow>,
    images: &[ImageRow],
    storage: Option<&Storage>,
    actor: Actor,
    now: DateTime<Utc>,
) -> Ticket {
    let can = actor.actions(&state(&row));
    let series = match (actor.staff, row.match_stage, row.match_key) {
        (true, Some(stage), Some(local)) => Some(TicketSeries {
            key: MatchKey { stage, local }.public(),
            single: row.single,
        }),
        _ => None,
    };
    let messages = messages
        .into_iter()
        .map(|m| TicketMessage {
            images: storage.map_or_else(Vec::new, |storage| {
                images
                    .iter()
                    .filter(|i| i.message_id == m.id)
                    .map(|i| TicketImage {
                        id: i.id,
                        url: storage.get_url(&i.object_key, now).into(),
                        content_type: i.content_type,
                    })
                    .collect()
            }),
            id: m.id,
            author: person(m.author_id, m.nickname),
            by_author: m.by_author,
            body: m.body,
            created_at: m.created_at,
        })
        .collect();
    Ticket {
        number: row.number,
        title: row.title,
        status: row.status,
        mine: row.author_id == Some(actor.user_id),
        author: person(row.author_id, row.author_nickname),
        assignee: person(row.assignee_id, row.assignee_nickname),
        assigned_at: row.assigned_at,
        closed_by: person(row.closed_by, row.closed_by_nickname),
        closed_at: row.closed_at,
        created_at: row.created_at,
        series,
        messages,
        can,
    }
}
