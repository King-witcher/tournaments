//! O campeão que de fato jogou um mapa, quando não é o do draft: a correção
//! da organização (`match_game_champions`), pelo `SetGame.champions`. Um
//! lugar é o que o draft tem no mapa: no duelo, o pick de cada lado; nos
//! times, o de cada jogador que conta (o que a tela mostra). A correção não
//! confere ban nem repetição (diz o que aconteceu) e não entra no draft: as
//! regras e o replay continuam vendo o pick; as estatísticas e a tela, ela.

use engine::core::{ChampionId, PlayerId};

use super::{
    games::PlayedChampion,
    result::Side,
    types::ChampionPlayed,
    veto::{Champion, MatchVeto, api_side},
};
use crate::shared::ApiError;

/// Um lugar do draft no mapa, com o campeão do pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub side: Side,
    /// Nos times, o jogador; `None` no duelo.
    pub player: Option<i64>,
    pub drafted: ChampionId,
}

/// Os lugares do draft no mapa `game` (vazio sem draft ou sem pick).
pub fn slots(veto: Option<&MatchVeto>, game: i16) -> Vec<Slot> {
    let (Some(veto), Ok(g)) = (veto, u8::try_from(game)) else {
        return Vec::new();
    };
    let state = &veto.state;
    let mut out: Vec<Slot> = [Side::A, Side::B]
        .into_iter()
        .zip(state.picks(g))
        .filter_map(|(side, pick)| {
            pick.map(|drafted| Slot {
                side,
                player: None,
                drafted,
            })
        })
        .collect();
    for a in state.team_picks(g) {
        if let (Some(drafted), Some(PlayerId(player))) = (a.champion(), a.player) {
            out.push(Slot {
                side: api_side(a.side),
                player: Some(player),
                drafted,
            });
        }
    }
    out
}

/// O que gravar num lugar.
#[derive(Debug, PartialEq, Eq)]
pub enum Write {
    /// Jogou outro campeão que não o do draft.
    Set { slot: Slot, champion: ChampionId },
    /// Jogou o do draft: sem correção.
    Clear { slot: Slot },
}

/// Uma troca do campeão de um lugar, para o registro.
#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub slot: Slot,
    pub from: ChampionId,
    pub to: ChampionId,
}

/// O que muda com `input` nos lugares `slots`, com as correções de agora
/// (`current`). 422 `match.champion_slot_unknown` para um lugar que o draft
/// do mapa não tem (ou repetido), `match.champion_unknown` para um slug que
/// não é de campeão do site.
pub fn plan(
    slots: &[Slot],
    current: &[PlayedChampion],
    input: &[ChampionPlayed],
    champions: &[Champion],
) -> Result<(Vec<Write>, Vec<Change>), ApiError> {
    let mut writes = Vec::new();
    let mut changes = Vec::new();
    let mut seen: Vec<Slot> = Vec::new();
    for entry in input {
        let slot = slots
            .iter()
            .find(|s| s.side == entry.side && s.player == entry.user_id)
            .copied()
            .filter(|s| !seen.contains(s))
            .ok_or(ApiError::invalid("match.champion_slot_unknown"))?;
        seen.push(slot);
        let to = champions
            .iter()
            .find(|c| c.slug == entry.champion)
            .map(|c| c.id)
            .ok_or(ApiError::invalid("match.champion_unknown"))?;
        let corrected = current
            .iter()
            .find(|c| c.side == slot.side && c.player_id == slot.player)
            .map(|c| ChampionId(c.champion_id));
        let from = corrected.unwrap_or(slot.drafted);
        if from == to {
            continue;
        }
        writes.push(if to == slot.drafted {
            Write::Clear { slot }
        } else {
            Write::Set { slot, champion: to }
        });
        changes.push(Change { slot, from, to });
    }
    Ok((writes, changes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn champion(id: i64, slug: &str) -> Champion {
        Champion {
            id: ChampionId(id),
            slug: slug.into(),
            name: slug.into(),
            active: true,
        }
    }

    fn input(side: Side, user_id: Option<i64>, champion: &str) -> ChampionPlayed {
        ChampionPlayed {
            side,
            user_id,
            champion: champion.into(),
        }
    }

    const A: Slot = Slot {
        side: Side::A,
        player: None,
        drafted: ChampionId(1),
    };
    const B: Slot = Slot {
        side: Side::B,
        player: None,
        drafted: ChampionId(2),
    };

    fn pool() -> Vec<Champion> {
        vec![
            champion(1, "ranger"),
            champion(2, "sorlag"),
            champion(3, "keel"),
        ]
    }

    #[test]
    fn sets_a_different_champion_and_clears_back_to_the_draft() {
        let (writes, changes) =
            plan(&[A, B], &[], &[input(Side::A, None, "keel")], &pool()).unwrap();
        assert_eq!(
            writes,
            vec![Write::Set {
                slot: A,
                champion: ChampionId(3)
            }]
        );
        assert_eq!(
            changes,
            vec![Change {
                slot: A,
                from: ChampionId(1),
                to: ChampionId(3)
            }]
        );

        let current = [PlayedChampion {
            side: Side::A,
            player_id: None,
            champion_id: 3,
            slug: "keel".into(),
            name: "keel".into(),
        }];
        let (writes, changes) = plan(
            &[A, B],
            &current,
            &[input(Side::A, None, "ranger")],
            &pool(),
        )
        .unwrap();
        assert_eq!(writes, vec![Write::Clear { slot: A }]);
        assert_eq!(changes[0].from, ChampionId(3));
    }

    #[test]
    fn the_same_champion_changes_nothing() {
        let entries = [
            input(Side::A, None, "ranger"),
            input(Side::B, None, "sorlag"),
        ];
        let (writes, changes) = plan(&[A, B], &[], &entries, &pool()).unwrap();
        assert!(writes.is_empty() && changes.is_empty());
    }

    #[test]
    fn refuses_unknown_or_repeated_slots_and_unknown_champions() {
        let code = |r: Result<_, ApiError>| r.err().map(|e| e.code);
        // Lado sem pick, jogador no duelo, o mesmo lugar duas vezes.
        assert_eq!(
            code(plan(&[A], &[], &[input(Side::B, None, "keel")], &pool())),
            Some("match.champion_slot_unknown")
        );
        assert_eq!(
            code(plan(
                &[A, B],
                &[],
                &[input(Side::A, Some(7), "keel")],
                &pool()
            )),
            Some("match.champion_slot_unknown")
        );
        let twice = [input(Side::A, None, "keel"), input(Side::A, None, "sorlag")];
        assert_eq!(
            code(plan(&[A, B], &[], &twice, &pool())),
            Some("match.champion_slot_unknown")
        );
        assert_eq!(
            code(plan(&[A, B], &[], &[input(Side::A, None, "nyx")], &pool())),
            Some("match.champion_unknown")
        );
    }
}
