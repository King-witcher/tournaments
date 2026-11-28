use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::teams::Team;

/// Quantos de quantos ("3 de 8 séries foram ao último mapa").
#[derive(Serialize, ToSchema, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    pub count: i32,
    pub of: i32,
}

/// Um placar de série (do vencedor e do perdedor; na série par empatada, os
/// dois iguais) e quantas séries terminaram nele.
#[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreCount {
    pub winner: i16,
    pub loser: i16,
    pub count: i32,
}

/// Os números das séries e dos mapas.
#[derive(Serialize, ToSchema, Debug, Default, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Séries decididas, W.O. inclusive.
    pub series: i32,
    /// Séries decididas por W.O. (do organizador ou por desistência), sem mapa.
    pub walkovers: i32,
    /// Mapas confirmados.
    pub games: i32,
    /// Séries com veto de mapas (algum ban ou pick de mapa).
    pub map_veto_series: i32,
    /// Séries com draft de campeões (algum ban ou pick de campeão).
    pub champion_draft_series: i32,
    /// Das séries de número ímpar de mapas (3 ou mais) decididas nos mapas,
    /// as que foram ao último possível (2–1 na melhor de 3).
    pub full_length: Ratio,
    /// Das séries de 3 mapas ou mais decididas nos mapas, com vencedor, as
    /// que o vencedor ganhou depois de perder o mapa 1.
    pub comebacks: Ratio,
    /// Os placares das séries de 2 mapas ou mais decididas nos mapas, do
    /// mais comum ao menos (no empate, o de mais mapas primeiro).
    pub scores: Vec<ScoreCount>,
}

/// Um mapa: o que foi jogado nele e o que o veto fez com ele.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq)]
pub struct MapStatistics {
    pub slug: String,
    pub name: String,
    /// Mapas confirmados nesta arena.
    pub played: i32,
    /// Escolhido no veto (pick de um lado).
    pub picked: i32,
    /// Banido no veto.
    pub banned: i32,
    /// Jogado como decisivo: o que sobrou do veto na série de número ímpar.
    pub deciders: i32,
    /// Séries com veto de mapas em que ele estava no pool: a base da taxa de ban.
    pub veto_series: i32,
    /// Mapas jogados nele depois de um lado escolhê-lo...
    pub picker_games: i32,
    /// ...e quantos desses quem escolheu venceu.
    pub picker_wins: i32,
    /// Média de frags somados dos dois lados por mapa; `null` sem placar.
    pub avg_frags: Option<f64>,
    /// Média da diferença de frags por mapa; `null` sem placar.
    pub avg_margin: Option<f64>,
}

/// Um campeão: escolhas nos mapas jogados, vitórias com ele e bans.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct ChampionStatistics {
    pub slug: String,
    pub name: String,
    /// Escolhas que foram jogadas (o pick de uma partida que não aconteceu
    /// não conta); no TDM, uma por jogador.
    pub picked: i32,
    /// Dessas, as do lado que venceu o mapa.
    pub wins: i32,
    /// Banido no draft (cada ban de cada lado).
    pub banned: i32,
}

/// Mapas, campeões e o resumo de um conjunto de torneios (ou de uma fase).
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq)]
pub struct Statistics {
    pub summary: Summary,
    /// Do mais jogado ao menos (no empate, o mais banido, depois o nome). Os
    /// mapas do pool sem jogo nem veto entram com zero.
    pub maps: Vec<MapStatistics>,
    /// Do mais escolhido ao menos (no empate, o mais banido, depois o nome),
    /// só os que foram escolhidos ou banidos. Vazio sem draft de campeões.
    pub champions: Vec<ChampionStatistics>,
}

/// Um mapa do ponto de vista de um time ou de uma pessoa.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct FocusMap {
    pub slug: String,
    pub name: String,
    pub played: i32,
    pub wins: i32,
    /// Escolhido pelo lado dele.
    pub picked: i32,
    /// Banido pelo lado dele.
    pub banned: i32,
    /// Banido pelo adversário, nas séries dele.
    pub banned_against: i32,
}

/// Um campeão do ponto de vista de um time ou de uma pessoa.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct FocusChampion {
    pub slug: String,
    pub name: String,
    /// Jogado por ele (no time: por qualquer jogador do time; na pessoa: por ela).
    pub picked: i32,
    pub wins: i32,
    /// Banido pelo lado dele.
    pub banned: i32,
    /// Banido pelo adversário, nas séries dele.
    pub banned_against: i32,
}

/// Os mapas e campeões de um time ou de uma pessoa: do mais jogado ao menos.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusStatistics {
    pub maps: Vec<FocusMap>,
    pub champions: Vec<FocusChampion>,
}

/// Filtro de `GET /tenants/{slug}/statistics` e de `.../members/{user_id}/statistics`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ModalityQuery {
    /// Jogadores por time (1: duelo; 2 a 4: TDM). Sem ele, o de mais mapas.
    #[param(minimum = 1, maximum = 4)]
    pub team_size: Option<i16>,
}

/// As estatísticas da comunidade numa modalidade.
#[derive(Serialize, ToSchema)]
pub struct TenantStatistics {
    /// As modalidades (jogadores por time) com torneio iniciado, em ordem.
    pub team_sizes: Vec<i16>,
    /// A modalidade mostrada; `null` sem torneio iniciado.
    pub team_size: Option<i16>,
    pub statistics: Statistics,
}

/// Filtros de `GET /tenants/{slug}/tournaments/{tournament}/statistics`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TournamentStatisticsQuery {
    /// Só esta fase (a posição, de 1 em diante). Sem ela, o torneio inteiro.
    #[param(minimum = 1)]
    pub stage: Option<i16>,
    /// O time (ou, no duelo, o jogador) de `teams` a detalhar.
    pub team: Option<i64>,
}

/// As estatísticas de um torneio.
#[derive(Serialize, ToSchema)]
pub struct TournamentStatistics {
    /// As fases com algum mapa ou série decidida, em ordem.
    pub stages: Vec<i16>,
    /// A fase mostrada; `null`: o torneio inteiro.
    pub stage: Option<i16>,
    pub statistics: Statistics,
    /// Os times que jogaram (algum mapa ou série decidida), para escolher um.
    pub teams: Vec<Team>,
    /// O time pedido em `team`, na fase mostrada; `null` sem pedido ou se ele
    /// não jogou no torneio.
    pub team: Option<FocusStatistics>,
}

/// Os mapas e campeões de um membro numa modalidade.
#[derive(Serialize, ToSchema)]
pub struct MemberStatistics {
    /// As modalidades em que ele jogou algum mapa, em ordem.
    pub team_sizes: Vec<i16>,
    /// A modalidade mostrada; `null` sem mapa jogado.
    pub team_size: Option<i16>,
    pub statistics: FocusStatistics,
}
