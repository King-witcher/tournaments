//! O torneio no registro de auditoria: o escopo de todo evento sobre ele (a
//! comunidade e o torneio, com os nomes de agora, que `find` já lê) e a
//! configuração nos nomes do PATCH (`UpdateTournament`), para o antes/depois
//! de `tournament.settings_changed`. A capa entra à parte, como `cover`
//! (`images`).

use chrono::{DateTime, Utc};
use serde::Serialize;

use super::{
    admission::Admission,
    db::StoredTournament,
    setup::TournamentMode,
    team_rules::TeamRules,
    types::{ChampionRules, StageFormat},
    veto::VetoSettings,
};
use crate::audit::{Action, Actor, Changes, Entry};

impl StoredTournament {
    /// Um evento sobre o torneio, feito por `actor`: a comunidade e o
    /// torneio com os nomes de agora. Grave com `audit::record`.
    pub fn audit(&self, action: Action, actor: Actor) -> Entry {
        Entry::new(action, actor)
            .tenant(self.tenant.get(), &self.tenant_name)
            .tournament(self.id.get(), &self.texts.name)
    }

    /// `audit` feito pela pessoa `user_id`.
    pub fn audit_by(&self, action: Action, user_id: i64) -> Entry {
        self.audit(action, Actor::User(user_id))
    }
}

/// O que o PATCH escreve, com os nomes do JSON dele.
#[derive(Serialize)]
struct Settings {
    slug: String,
    mode: TournamentMode,
    team_size: i32,
    name: String,
    description: String,
    rules: String,
    admission: Admission,
    reserve_signup: bool,
    max_participants: i32,
    champion_rules: ChampionRules,
    stages: Vec<StageFormat>,
    starts_at: Option<DateTime<Utc>>,
    check_in: bool,
    contest_minutes: i32,
    counts_for_rating: bool,
    veto: VetoSettings,
    team_rules: TeamRules,
    screenshots_required: bool,
}

impl From<&StoredTournament> for Settings {
    fn from(t: &StoredTournament) -> Self {
        Self {
            slug: t.slug.clone(),
            mode: t.setup.mode,
            team_size: t.setup.team_size,
            name: t.texts.name.clone(),
            description: t.texts.description.clone(),
            rules: t.texts.rules.clone(),
            admission: t.admission,
            reserve_signup: t.reserve_signup,
            max_participants: t.setup.max_participants,
            champion_rules: t.setup.champion_rules.into(),
            stages: t.setup.stages.iter().map(|s| (*s).into()).collect(),
            starts_at: t.schedule.starts_at,
            check_in: t.schedule.check_in,
            contest_minutes: t.contest_minutes,
            counts_for_rating: t.counts_for_rating,
            veto: VetoSettings {
                map_mode: t.setup.veto.map_mode,
                order: t.setup.veto.order,
                map_pool: t.map_pool.iter().map(|m| m.slug.clone()).collect(),
                champion_phase: t.setup.veto.champion_phase,
                pick_order: t.setup.veto.pick_order,
                step_seconds: t.setup.veto.step_seconds,
                team_pick_seconds: t.setup.veto.team_pick_seconds,
            },
            team_rules: t.setup.team_rules,
            screenshots_required: t.screenshots_required,
        }
    }
}

/// O que o PATCH mudou, campo a campo (`stages` e `veto.map_pool` são
/// listas, comparadas inteiras; regras longas entram sem os valores). Vazio
/// se nada mudou.
pub fn settings_changes(before: &StoredTournament, after: &StoredTournament) -> Changes {
    Changes::of(&Settings::from(before), &Settings::from(after))
}
