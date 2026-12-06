//! A campanha de um time no torneio, para a página do time: onde ele está
//! (o mesmo lugar de `mine`) e as séries dele em todas as fases começadas,
//! cada uma como a chave a mostra (`view::summary`), na ordem em que foram
//! decididas e, depois, as que faltam, na ordem da chave.

use engine::core::{Occupant, ParticipantId};
use sqlx::PgConnection;

use super::{
    due,
    mine::{self, Place},
    progress,
    result::Side,
    stage::{self, FIRST_STAGE},
    types::{MatchState, TeamSeries},
    view::{self, Viewer},
};
use crate::{
    shared::ApiError,
    teams::{StoredTeam, Team},
    tenants::TenantMember,
    tournaments::StoredTournament,
};

pub struct Campaign {
    /// O lugar do time e a fase de que ele fala; `None` antes do início.
    pub place: Option<(Place, i16)>,
    pub series: Vec<TeamSeries>,
    /// Os adversários das séries, cada um uma vez, para nomear os lados.
    pub opponents: Vec<Team>,
}

/// A campanha do time `team` em `tournament` (já lido por `find_visible`),
/// como `member` a vê. Antes do início, sem lugar nem séries. Uma leitura da
/// fase por fase começada.
pub async fn campaign<R>(
    conn: &mut PgConnection,
    member: &TenantMember<R>,
    tournament: StoredTournament,
    team: i64,
) -> Result<Campaign, ApiError> {
    if !tournament.status.has_started() {
        return Ok(Campaign {
            place: None,
            series: Vec::new(),
            opponents: Vec::new(),
        });
    }
    let (tournament, current) = due::current_from(conn, member, tournament, None).await?;
    let me = ParticipantId(team);
    let place = mine::locate(conn, &tournament, &current, Some(me)).await?;
    let mut series = Vec::new();
    let mut opponents: Vec<Team> = Vec::new();
    for number in FIRST_STAGE..=current.number {
        let loaded;
        let stage = if number == current.number {
            &current
        } else {
            loaded = stage::load(conn, &tournament, number).await?;
            &loaded
        };
        if stage.entrant(me).is_none() {
            continue;
        }
        let viewer = Viewer::new(member, stage);
        let league = progress::League::of(stage);
        let mut found: Vec<(i32, TeamSeries)> = Vec::new();
        for m in stage.bracket.matches() {
            let (a, b) = view::occupants(stage, m);
            let (side, other) = match (a, b) {
                (Occupant::Participant(p), other) if p == me => (Side::A, other),
                (other, Occupant::Participant(p)) if p == me => (Side::B, other),
                _ => continue,
            };
            let summary = view::summary(tournament.status, stage, m, &viewer, &league);
            if summary.state == MatchState::Bye {
                continue;
            }
            if let Occupant::Participant(p) = other
                && let Some(t) = stage.entrant(p)
                && !opponents.iter().any(|o| o.id == t.id)
            {
                opponents.push(StoredTeam::view(t));
            }
            // As decididas pela ordem do replay; as outras depois, na da chave.
            let order = stage.result(m.id).map_or(i32::MAX, |r| r.position);
            found.push((
                order,
                TeamSeries {
                    stage: u16::try_from(stage.number).unwrap_or(1),
                    format: stage.format.into(),
                    part_rounds: view::part_rounds(stage, m.id.side),
                    side,
                    summary,
                },
            ));
        }
        found.sort_by_key(|(order, _)| *order);
        series.extend(found.into_iter().map(|(_, s)| s));
    }
    Ok(Campaign {
        place: Some(place),
        series,
        opponents,
    })
}
