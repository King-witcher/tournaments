//! Um time como a API o usa: quem ocupa um lado da chave (o `ParticipantId`
//! do `engine`), com os jogadores. No duelo, o time de um jogador.

use chrono::{DateTime, Utc};
use engine::core::ParticipantId;

use super::types::{Team, TeamMember};
use crate::audit::{Target, TargetType};

/// Um time do torneio, com os inscritos dele (o capitão primeiro, depois na
/// ordem de inscrição).
#[derive(Debug, Clone)]
pub struct StoredTeam {
    /// `teams.id`: o `ParticipantId` do `engine`.
    pub id: i64,
    /// `None` no duelo e nos times sem nome.
    pub name: Option<String>,
    /// Do duelo (time de um jogador só, que se chama pelo apelido dele).
    pub solo: bool,
    pub seed: Option<i32>,
    /// O rating do time congelado no início, em centésimos, para o menor
    /// rating (`lifecycle`); `None` antes do início e sem esse desempate.
    pub rating_at_start: Option<i32>,
    /// `user_id` do capitão: um dos `members`, menos no TDM desistido, que
    /// guarda o de quando desistiu (ele pode ter ido para outro time).
    pub captain: i64,
    /// O apelido do capitão quando ele não é do time (o desistido cujo
    /// capitão foi para outro time, ou que ficou sem jogadores); senão,
    /// `None`.
    pub former_captain: Option<String>,
    /// Desistiu do torneio em andamento.
    pub withdrawn: bool,
    /// Quando desistiu.
    pub withdrawn_at: Option<DateTime<Utc>>,
    pub members: Vec<StoredMember>,
    /// Fases 2 em diante: a presença confirmada e o seed do time em cada uma
    /// (`stage_teams`), na ordem das fases.
    pub stages: Vec<StageTeam>,
    /// Sem série a jogar no torneio em andamento, como gravado
    /// (`teams.bracket_done_at`; `matches` acerta a cada mudança da chave).
    pub bracket_done: bool,
}

/// O time numa fase da 2 em diante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub struct StageTeam {
    pub stage: i16,
    /// Quando confirmou presença no check-in da fase.
    pub checked_in_at: Option<DateTime<Utc>>,
    /// O seed na fase: entrou nela.
    pub seed: Option<i32>,
}

/// Um jogador do time.
#[derive(Debug, Clone)]
pub struct StoredMember {
    pub user_id: i64,
    /// Apelido no tenant (vazio: a conta foi excluída).
    pub nickname: String,
    pub avatar_url: Option<String>,
    /// Saiu da comunidade (ou foi removido).
    pub left: bool,
}

/// Os times da fase `stage` de `teams` (os da fase 1, de `seeded`), na ordem
/// dos seeds dela e com o seed dela em `seed`: dentro da fase, é o que vale
/// (lado `a`, quem começa o veto, a ordem da chave no desempate).
pub fn stage_entrants(teams: &[StoredTeam], stage: i16) -> Vec<StoredTeam> {
    if stage == 1 {
        return teams.to_vec();
    }
    let mut entrants: Vec<StoredTeam> = teams
        .iter()
        .filter_map(|t| {
            let seed = t.stage_seed(stage)?;
            Some(StoredTeam {
                seed: Some(seed),
                ..t.clone()
            })
        })
        .collect();
    entrants.sort_by_key(|t| t.seed);
    entrants
}

impl StoredTeam {
    pub const fn participant(&self) -> ParticipantId {
        ParticipantId(self.id)
    }

    /// A linha do time na fase `stage` (2 em diante), se há.
    pub fn in_stage(&self, stage: i16) -> Option<&StageTeam> {
        self.stages.iter().find(|s| s.stage == stage)
    }

    /// O seed do time na fase `stage`: o de `teams` na 1, o de `stage_teams`
    /// nas outras. `None`: não entrou nela.
    pub fn stage_seed(&self, stage: i16) -> Option<i32> {
        if stage == 1 {
            self.seed
        } else {
            self.in_stage(stage).and_then(|s| s.seed)
        }
    }

    /// Confirmou presença no check-in da fase `stage`.
    pub fn checked_in_for(&self, stage: i16) -> bool {
        self.in_stage(stage)
            .is_some_and(|s| s.checked_in_at.is_some())
    }

    /// Desistiu antes de `at` (o início de uma fase); sem `at`, desistiu.
    pub fn withdrawn_before(&self, at: Option<DateTime<Utc>>) -> bool {
        match (self.withdrawn_at, at) {
            (Some(w), Some(at)) => w < at,
            (Some(_), None) => true,
            (None, _) => false,
        }
    }

    /// `user_id` joga por este time.
    pub fn has(&self, user_id: i64) -> bool {
        self.members.iter().any(|m| m.user_id == user_id)
    }

    /// Os `user_id` dos jogadores, para os avisos.
    pub fn user_ids(&self) -> Vec<i64> {
        self.members.iter().map(|m| m.user_id).collect()
    }

    /// Fora do torneio: desistiu ou nenhum jogador dele continua na
    /// comunidade. Toda partida pronta com ele vira W.O. para o adversário.
    pub fn out(&self) -> bool {
        self.withdrawn || self.members.iter().all(|m| m.left)
    }

    /// O nome que vai como texto nos avisos (`opponent`, pódio, Discord): o
    /// do time; sem nome, o apelido do capitão (no duelo, o único jogador; no
    /// desistido, o de quando desistiu, `former_captain`). A tela monta o
    /// mesmo pelo `Team` ("Time de {capitão}" nos times sem nome).
    pub fn display_name(&self) -> String {
        self.name.clone().unwrap_or_else(|| {
            self.former_captain.clone().unwrap_or_else(|| {
                self.members
                    .iter()
                    .find(|m| m.user_id == self.captain)
                    .or(self.members.first())
                    .map(|m| m.nickname.clone())
                    .unwrap_or_default()
            })
        })
    }

    /// O capitão, se ele é do time: quem age e recebe os avisos pelo time (o
    /// desistido pode guardar um capitão que foi para outro time).
    pub fn acting_captain(&self) -> Option<i64> {
        self.has(self.captain).then_some(self.captain)
    }

    /// O time como alvo do registro de auditoria (`audit_target`).
    pub fn audit_target(&self, teams: bool) -> Target {
        audit_target(teams, self.id, self.name.as_deref(), self.captain)
    }

    /// Como a API mostra o time.
    pub fn view(&self) -> Team {
        Team {
            id: self.id,
            name: self.name.clone(),
            solo: self.solo,
            seed: self.seed,
            captain: self.captain,
            former_captain: self.former_captain.clone(),
            withdrawn: self.withdrawn,
            members: self.members.iter().map(StoredMember::view).collect(),
        }
    }
}

impl StoredMember {
    /// Como a API mostra o jogador.
    pub fn view(&self) -> TeamMember {
        TeamMember {
            user_id: self.user_id,
            nickname: self.nickname.clone(),
            avatar_url: self.avatar_url.clone(),
            left: self.left,
        }
    }
}

/// A capitania que passou sozinha de `from` a `to` (quem saiu e quem ficou),
/// no `details` do registro (`captain`, `from_captain`), no formato do
/// antes/depois.
pub fn captain_passed(from: i64, to: i64) -> serde_json::Value {
    serde_json::json!({ "from": from, "to": to })
}

/// O time `id` como alvo do registro de auditoria: no TDM (`teams`), o time,
/// pelo nome, ou `#id` sem nome (o "Time de {capitão}" da tela seria nome de
/// pessoa, que o registro não copia); no duelo, o jogador (`captain`).
pub fn audit_target(teams: bool, id: i64, name: Option<&str>, captain: i64) -> Target {
    if !teams {
        return Target::user(captain);
    }
    let label = name.map_or_else(|| format!("#{id}"), str::to_owned);
    Target::new(TargetType::Team, Some(id), label)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(user_id: i64, nickname: &str, left: bool) -> StoredMember {
        StoredMember {
            user_id,
            nickname: nickname.into(),
            avatar_url: None,
            left,
        }
    }

    fn team(name: Option<&str>, members: Vec<StoredMember>) -> StoredTeam {
        StoredTeam {
            id: 1,
            name: name.map(Into::into),
            solo: members.len() == 1,
            seed: Some(1),
            rating_at_start: None,
            captain: members[0].user_id,
            former_captain: None,
            withdrawn: false,
            withdrawn_at: None,
            members,
            stages: Vec::new(),
            bracket_done: false,
        }
    }

    #[test]
    fn out_when_withdrawn_or_everyone_left() {
        let duel = team(None, vec![member(7, "Ana", false)]);
        assert!(!duel.out());
        assert!(team(None, vec![member(7, "Ana", true)]).out());
        assert!(
            StoredTeam {
                withdrawn: true,
                ..duel
            }
            .out()
        );
        let two = team(None, vec![member(7, "Ana", true), member(8, "Bia", false)]);
        assert!(!two.out());
    }

    #[test]
    fn display_name_is_the_name_or_the_captain() {
        assert_eq!(
            team(None, vec![member(7, "Ana", false)]).display_name(),
            "Ana"
        );
        let named = team(Some("Os Bons"), vec![member(7, "Ana", false)]);
        assert_eq!(named.display_name(), "Os Bons");
        let two = team(None, vec![member(7, "Ana", false), member(8, "Bia", false)]);
        assert_eq!(two.display_name(), "Ana");
    }
}
