use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    matches::TeamSeries,
    my_tournaments::{MyPlacement, Situation},
    teams::{Team, TeamMember},
};

/// Um time no torneio, para a página dele.
#[derive(Serialize, ToSchema)]
pub struct TeamPage {
    pub team: Team,
    /// Quem jogou algum mapa pelo time e não está mais nele (substituído,
    /// tirado do time ou levado a outro), pelo apelido.
    pub former_players: Vec<TeamMember>,
    /// A situação do time no torneio (`playing`, `eliminated`, `champion`,
    /// `withdrawn`, `tie_pending`, `awaiting_stage`, `stage_check_in_pending`,
    /// `substitute`); `null` antes do início e no time que ficou fora da
    /// chave.
    pub situation: Option<Situation>,
    /// A fase de que a situação fala; `null` sem ela.
    pub stage: Option<u16>,
    /// Colocação de quem terminou, desistiu ou venceu, quando já se definiu.
    pub placement: Option<MyPlacement>,
    /// As séries do time em todas as fases começadas: as decididas na ordem
    /// em que foram decididas, depois as que faltam, na ordem da chave. Sem
    /// os byes.
    pub series: Vec<TeamSeries>,
    /// Os adversários das séries, cada um uma vez.
    pub opponents: Vec<Team>,
}
