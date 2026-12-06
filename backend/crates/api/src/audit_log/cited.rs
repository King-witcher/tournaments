//! As pessoas e os times citados pelo id dentro de `details` e `changes` (o
//! registro guarda só o id, para a anonimização valer sem reescrevê-lo), que
//! a página devolve com os nomes de agora (`AuditPage.people`, `.teams`).
//!
//! Pessoas: `out`, `in`, `player`, `uploaded_by`, `players` (lista) e
//! `captain`/`from_captain` (`{from, to}`) em `details`; `captain` (`{from,
//! to}`) e os jogadores e o capitão de cada time de `teams` em `changes`.
//! Times: `from` (o time de onde veio, só nas ações `team.*`) e `teams`
//! (lista, o desempate) em `details`; o `id` de cada time de `teams` e as
//! listas de `team_ids` em `changes`; e o time alvo (`target`).

use std::collections::BTreeSet;

use serde_json::Value;

use super::types::AuditEvent;
use crate::audit::TargetType;

/// Os ids citados numa página, sem repetir, em ordem.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Cited {
    pub people: BTreeSet<i64>,
    pub teams: BTreeSet<i64>,
}

/// Os ids de pessoa e de time citados pelos eventos.
pub fn cited<'a>(events: impl IntoIterator<Item = &'a AuditEvent>) -> Cited {
    let mut cited = Cited::default();
    for event in events {
        let team_action = event.action.domain() == "team";
        collect(&mut cited, &event.details, &event.changes, team_action);
        // O time alvo sem nome (`#id`) se chama pelo capitão de agora.
        if let Some(target) = &event.target
            && matches!(target.kind, TargetType::Team)
        {
            cited.teams.extend(target.id);
        }
    }
    cited
}

fn collect(cited: &mut Cited, details: &Value, changes: &Value, team_action: bool) {
    let people = &mut cited.people;
    for key in ["out", "in", "player", "uploaded_by"] {
        people.extend(details[key].as_i64());
    }
    people.extend(ids(&details["players"]));
    for key in ["captain", "from_captain"] {
        people.extend(from_to(&details[key]).flat_map(Value::as_i64));
    }
    people.extend(from_to(&changes["captain"]).flat_map(Value::as_i64));
    if team_action {
        cited.teams.extend(details["from"].as_i64());
    }
    cited.teams.extend(ids(&details["teams"]));
    for side in from_to(&changes["team_ids"]) {
        cited.teams.extend(ids(side));
    }
    for side in from_to(&changes["teams"]) {
        for team in side.as_array().into_iter().flatten() {
            cited.teams.extend(team["id"].as_i64());
            cited.people.extend(ids(&team["members"]));
            cited.people.extend(team["captain"].as_i64());
        }
    }
}

/// Os dois lados de um `{from, to}` (os que existem).
fn from_to(change: &Value) -> impl Iterator<Item = &Value> {
    [&change["from"], &change["to"]]
        .into_iter()
        .filter(|v| !v.is_null())
}

/// Os números de uma lista (nada, se não é lista).
fn ids(list: &Value) -> impl Iterator<Item = i64> + '_ {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn of(details: Value, changes: Value, team_action: bool) -> Cited {
        let mut cited = Cited::default();
        collect(&mut cited, &details, &changes, team_action);
        cited
    }

    fn set(ids: &[i64]) -> BTreeSet<i64> {
        ids.iter().copied().collect()
    }

    #[test]
    fn the_formation_cites_every_team_player_and_captain() {
        let changes = json!({ "teams": {
            "from": [{ "id": 1, "members": [10, 11], "captain": 10, "name": "A" }],
            "to": [
                { "id": 1, "members": [10], "captain": 10 },
                { "id": null, "members": [11, 12], "captain": 12 },
            ],
        }});
        let cited = of(json!({}), changes, true);
        assert_eq!(cited.people, set(&[10, 11, 12]));
        assert_eq!(cited.teams, set(&[1]));
    }

    #[test]
    fn details_cite_people_teams_and_the_captain_passed() {
        let details = json!({
            "out": 1, "in": 2, "from": 7,
            "captain": { "from": 1, "to": 3 },
            "from_captain": { "from": 2, "to": 4 },
        });
        let cited = of(details, json!({}), true);
        assert_eq!(cited.people, set(&[1, 2, 3, 4]));
        assert_eq!(cited.teams, set(&[7]));
        let merged = of(json!({ "from": 7, "players": [5, 6] }), json!({}), true);
        assert_eq!(merged.people, set(&[5, 6]));
        // O número de jogadores do time mantido desfalcado não é id.
        let kept = of(json!({ "players": 2 }), json!({}), true);
        assert_eq!(kept, Cited::default());
    }

    #[test]
    fn changes_cite_the_captain_and_the_seeding() {
        let changes = json!({
            "captain": { "from": 1, "to": 2 },
            "team_ids": { "from": [5, 6], "to": [6, 5] },
        });
        let cited = of(json!({}), changes, true);
        assert_eq!(cited.people, set(&[1, 2]));
        assert_eq!(cited.teams, set(&[5, 6]));
    }

    #[test]
    fn from_is_a_team_only_in_team_actions_and_hidden_values_cite_nothing() {
        assert_eq!(of(json!({ "from": 7 }), json!({}), false), Cited::default());
        // `{}`: mudou, sem os valores; o número de times do sorteio.
        let cited = of(json!({ "teams": 2 }), json!({ "captain": {} }), true);
        assert_eq!(cited, Cited::default());
    }
}
