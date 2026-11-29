//! As respostas das estatísticas. Tudo é contagem crua: as taxas, o corte de
//! amostra dos rankings e a ordem deles ficam com o front. O vocabulário dos
//! campos:
//!
//! - **conjunto**: os mapas confirmados do escopo (a comunidade numa
//!   modalidade, o torneio numa fase) que passam pelos filtros de jogador (ou
//!   time), mapa e campeão, combinados.
//! - **lado da perspectiva** (`side_*`): com filtro de jogador ou time, o lado
//!   dele em cada mapa ou série; só com filtro de campeão, o lado que jogou o
//!   campeão. O espelho (o campeão filtrado nos dois lados do mapa) fica fora
//!   de todo `side_*` daquele mapa. Sem perspectiva, os `side_*` são 0.
//! - **séries do veto e do draft**: as séries decididas nos mapas (o W.O. não
//!   entra) do escopo, só as do jogador ou time quando filtrado; não dependem
//!   do filtro de mapa nem de campeão, que só escondem uma parte (com mapa, o
//!   draft de campeões fica zerado; com campeão, o veto de mapas), porque o veto
//!   e os bans são da série, não de um mapa.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::{teams::Team, tenants::PersonLabel, tournaments::TournamentLabel};

/// Quantos de quantos ("3 de 8 séries foram ao último mapa").
#[derive(Serialize, ToSchema, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Ratio {
    pub count: i32,
    pub of: i32,
}

/// Um mapa ou um campeão: o slug (o valor do filtro) e o nome, igual em
/// todos os idiomas.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct StatisticsLabel {
    pub slug: String,
    pub name: String,
}

/// Um placar de série (do vencedor e do perdedor; na série par empatada, os
/// dois iguais) e quantas séries terminaram nele.
#[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreCount {
    pub winner: i16,
    pub loser: i16,
    pub count: i32,
}

/// Um placar de série do lado do jogador ou time filtrado.
#[derive(Serialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SideScore {
    /// Mapas que ele venceu.
    pub won: i16,
    /// Mapas que ele perdeu.
    pub lost: i16,
    pub count: i32,
}

/// A campanha do jogador ou time filtrado.
#[derive(Serialize, ToSchema, Debug, Default, Clone, PartialEq, Eq)]
pub struct Record {
    /// Das séries do resumo (W.O. inclusive), as que ele venceu...
    pub series_won: i32,
    /// ...as que perdeu...
    pub series_lost: i32,
    /// ...e as que empataram (série par do todos contra todos).
    pub series_drawn: i32,
    /// Mapas do conjunto que ele venceu (com filtro de campeão, fora o espelho).
    pub games_won: i32,
    pub games_lost: i32,
    /// Os placares das séries de 2 mapas ou mais decididas nos mapas, do lado
    /// dele, do mais comum ao menos (no empate, o de mais mapas, depois o de
    /// mais vitórias).
    pub scores: Vec<SideScore>,
}

/// Os números das séries e dos mapas do conjunto.
#[derive(Serialize, ToSchema, Debug, Default, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Séries decididas (W.O. inclusive) do escopo, as do jogador ou time
    /// quando filtrado; com filtro de mapa ou campeão, só as que têm algum
    /// mapa do conjunto (então sem W.O.). É a base dos números de série daqui.
    pub series: i32,
    /// Dessas, as decididas por W.O. (do organizador ou por desistência).
    pub walkovers: i32,
    /// Mapas do conjunto.
    pub games: i32,
    /// Das séries de número ímpar de mapas (3 ou mais) decididas nos mapas,
    /// as que foram ao último possível (2–1 na melhor de 3).
    pub full_length: Ratio,
    /// Das séries de 3 mapas ou mais decididas nos mapas, com vencedor, as
    /// que o vencedor ganhou depois de perder o mapa 1.
    pub comebacks: Ratio,
    /// Os placares das séries de 2 mapas ou mais decididas nos mapas, do
    /// mais comum ao menos (no empate, o de mais mapas primeiro).
    pub scores: Vec<ScoreCount>,
    /// "O favorito vence": das séries com vencedor e rating dos dois lados
    /// (diferentes) antes do mapa 1, as vencidas pelo de rating maior. O
    /// rating de um lado é a média do de cada jogador da escalação do mapa 1,
    /// logo antes dele; só os torneios que contam para o rating têm.
    pub favorite_wins: Ratio,
    /// Com filtro de jogador ou time, a campanha dele; `null` sem.
    pub record: Option<Record>,
}

/// Um mapa (arena): o que foi jogado nele e o que o veto fez com ele.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct MapStatistics {
    pub slug: String,
    pub name: String,
    /// Mapas do conjunto jogados nele.
    pub played: i32,
    /// Desses, os com lado da perspectiva (fora o espelho): a base de `side_wins`.
    pub side_games: i32,
    /// Desses, os que o lado da perspectiva venceu.
    pub side_wins: i32,
    /// Mapas do conjunto jogados nele depois de um lado escolhê-lo no veto:
    /// a base de "vence quem escolhe"...
    pub picker_games: i32,
    /// ...e quantos desses quem escolheu venceu.
    pub picker_wins: i32,
    /// Mapas do conjunto nele com placar: a base das somas de frags.
    pub scored: i32,
    /// Soma dos frags dos dois lados nos mapas com placar (média: `/ scored`).
    pub frags: i32,
    /// Soma da diferença de frags nos mapas com placar (média: `/ scored`).
    pub margin: i32,
    /// Mapas com placar e lado da perspectiva (fora o espelho)...
    pub side_scored: i32,
    /// ...a soma dos frags do lado da perspectiva neles...
    pub side_frags: i32,
    /// ...e a dos frags do outro lado.
    pub side_frags_against: i32,
    /// Séries do veto (com veto de mapas) em que ele estava no pool: a base da
    /// barra `banned` + `picked` + `deciders` + `leftover`, que soma isto.
    pub veto_series: i32,
    /// Banido no veto (e não jogado na série).
    pub banned: i32,
    /// Escolhido por um lado.
    pub picked: i32,
    /// Jogado sem ninguém escolher: o decisivo da série de número ímpar e,
    /// na série par, o que sobrou e foi jogado.
    pub deciders: i32,
    /// Sobrou do veto e não foi jogado (a série acabou antes do decisivo).
    pub leftover: i32,
    /// Dos `banned`, os banidos pelo lado do jogador ou time filtrado (os
    /// outros, pelo adversário dele).
    pub side_banned: i32,
    /// Dos `picked`, os escolhidos pelo lado do jogador ou time filtrado.
    pub side_picked: i32,
    /// Lados que o baniram primeiro na série (cada lado tem o seu primeiro ban).
    pub first_bans: i32,
    /// Dos `first_bans`, os do lado do jogador ou time filtrado.
    pub side_first_bans: i32,
}

/// Os mapas e o veto de mapas.
#[derive(Serialize, ToSchema, Debug, Default, Clone, PartialEq, Eq)]
pub struct MapsStatistics {
    /// Séries do veto com veto de mapas (algum ban ou pick de mapa); 0 com
    /// filtro de campeão.
    pub veto_series: i32,
    /// Lados com algum ban de mapa nessas séries (até 2 por série): a base de
    /// `first_bans`.
    pub first_ban_sides: i32,
    /// Desses, os do lado do jogador ou time filtrado: a base de `side_first_bans`.
    pub side_first_ban_sides: i32,
    /// Os mapas jogados no conjunto ou que estavam no pool de alguma série do
    /// veto, do mais jogado ao menos (no empate, o de mais séries do veto,
    /// depois o nome).
    pub maps: Vec<MapStatistics>,
}

/// Um campeão: escolhas nos mapas do conjunto e o draft das séries.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct ChampionStatistics {
    pub slug: String,
    pub name: String,
    /// Vezes que foi jogado nos mapas do conjunto (o que jogou de fato: o pick
    /// do draft ou a correção da organização; no TDM, uma por jogador; o
    /// espelho conta dos dois lados). Com filtro de jogador, só as dele; com
    /// time, as do time; só com filtro de campeão, as do lado que jogou o
    /// campeão filtrado.
    pub picked: i32,
    /// Dessas, as sem o mesmo campeão do outro lado do mapa: a base de `wins`.
    pub decided: i32,
    /// Dessas, as do lado que venceu o mapa.
    pub wins: i32,
    /// Séries do draft em que foi jogado ou banido, por qualquer lado: a base
    /// é `ChampionsStatistics.draft_series`.
    pub presence: i32,
    /// Bans dele nas séries do draft (cada ban de cada lado).
    pub banned: i32,
    /// Dos `banned`, os do lado do jogador ou time filtrado (os outros, do
    /// adversário dele).
    pub side_banned: i32,
    /// Lados que o baniram primeiro na série.
    pub first_bans: i32,
    /// Dos `first_bans`, os do lado do jogador ou time filtrado.
    pub side_first_bans: i32,
}

/// O campeão filtrado contra outro, no duelo.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct Matchup {
    /// O campeão do outro lado.
    pub slug: String,
    pub name: String,
    /// Mapas que o campeão filtrado venceu contra ele...
    pub wins: i32,
    /// ...e que perdeu.
    pub losses: i32,
}

/// Os campeões e o draft.
#[derive(Serialize, ToSchema, Debug, Default, Clone, PartialEq, Eq)]
pub struct ChampionsStatistics {
    /// Séries do draft com draft de campeões (algum ban ou pick de campeão):
    /// a base de `presence`; 0 com filtro de mapa.
    pub draft_series: i32,
    /// Lados com algum ban de campeão nessas séries: a base de `first_bans`.
    pub first_ban_sides: i32,
    /// Desses, os do lado do jogador ou time filtrado.
    pub side_first_ban_sides: i32,
    /// Os campeões jogados no conjunto ou banidos nas séries do draft, do mais
    /// jogado ao menos (no empate, o de mais presença, o mais banido, o nome).
    pub champions: Vec<ChampionStatistics>,
    /// Só no duelo e com filtro de campeão: cada campeão que o filtrado
    /// enfrentou nos mapas do conjunto (espelho fora), do mais enfrentado ao
    /// menos (no empate, mais vitórias, depois o nome). Vazio nos outros casos.
    pub matchups: Vec<Matchup>,
}

/// Um jogador nos mapas do conjunto, para os líderes.
#[derive(Serialize, ToSchema, Debug, Clone, PartialEq, Eq)]
pub struct PlayerStatistics {
    pub player: PersonLabel,
    /// Mapas do conjunto em que estava na escalação (com filtro de campeão,
    /// os em que ele jogou o campeão).
    pub games: i32,
    /// Desses, fora o espelho do campeão filtrado: a base de `wins`.
    pub decided: i32,
    pub wins: i32,
    /// Só no duelo (no TDM o placar é do time, e estes ficam 0): mapas com
    /// placar...
    pub scored: i32,
    /// ...os frags dele neles...
    pub frags: i32,
    /// ...e os sofridos (saldo: `frags - frags_against`; por mapa: `/ scored`).
    pub frags_against: i32,
    /// Campeões diferentes que ele jogou nesses mapas.
    pub champions: i32,
}

/// Um lado de um destaque.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct HighlightSide {
    pub team: Team,
    /// Nos destaques de mapa, os frags dele (`null` sem placar); nos de
    /// série, os mapas que venceu (`null` no W.O.).
    pub score: Option<i16>,
    pub won: bool,
    /// O rating do lado antes do mapa 1 da série (média da escalação);
    /// `null` sem rating.
    pub rating: Option<i32>,
    /// É o lado do jogador ou time filtrado (ou, só com filtro de campeão, o
    /// que jogou o campeão).
    pub focus: bool,
}

/// Um destaque, que leva à série: `/{tenant}/{tournament.slug}/matches/{match}`.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct Highlight {
    pub tournament: TournamentLabel,
    /// A partida, pelo código público (`wb-1-3`; `s2-wb-1-3` da fase 2 em
    /// diante).
    #[serde(rename = "match")]
    pub match_key: String,
    /// Nos destaques de mapa, o número dele na série; `null` nos de série.
    pub game: Option<i16>,
    /// A arena do mapa; `null` nos de série e no mapa sem arena.
    pub map: Option<StatisticsLabel>,
    pub a: HighlightSide,
    pub b: HighlightSide,
    /// O número do destaque: a diferença de frags (goleada, derrota, mais
    /// disputado), a soma de frags (mais frags), a diferença de rating (zebra)
    /// ou o maior atraso em mapas revertido (virada).
    pub value: i32,
    /// Quando o mapa (ou o último mapa da série) confirmou.
    pub at: DateTime<Utc>,
}

/// Os destaques do conjunto; cada um `null` sem candidato. No empate, o mais
/// recente.
#[derive(Serialize, ToSchema, Debug, Clone, Default)]
pub struct Highlights {
    /// A maior diferença de frags num mapa; com perspectiva, numa vitória do
    /// lado da perspectiva.
    pub biggest_win: Option<Highlight>,
    /// Só com perspectiva: a maior diferença de frags numa derrota dele.
    pub biggest_loss: Option<Highlight>,
    /// O mapa mais disputado: a menor diferença de frags (no empate, mais
    /// frags somados).
    pub closest: Option<Highlight>,
    /// Mais frags somados dos dois lados num mapa.
    pub most_frags: Option<Highlight>,
    /// A maior zebra: a série vencida pelo lado de rating menor, com a maior
    /// diferença de rating antes do mapa 1; com filtro de jogador ou time, só
    /// as que ele venceu. Sem rating, `null`.
    pub upset: Option<Highlight>,
    /// A maior virada: a série com o maior atraso em mapas que o vencedor
    /// reverteu; com filtro de jogador ou time, só as dele.
    pub comeback: Option<Highlight>,
}

/// Tudo o que a página mostra, contado do conjunto.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct Statistics {
    /// O escopo é de duelo (um contra um): só nele há confrontos de campeões
    /// e frags de jogador.
    pub duel: bool,
    pub summary: Summary,
    pub highlights: Highlights,
    pub maps: MapsStatistics,
    pub champions: ChampionsStatistics,
    /// Os jogadores dos mapas do conjunto, do que mais jogou ao que menos (no
    /// empate, mais vitórias, depois o apelido). Vazio com filtro de jogador
    /// ou time.
    pub players: Vec<PlayerStatistics>,
}

/// Filtros de `GET /tenants/{slug}/statistics`. O filtro que não vale no
/// escopo (mapa ou campeão que não aparece nele, jogador sem mapa nele) é
/// ignorado, sem erro: `filters` diz o que foi aplicado.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TenantStatisticsQuery {
    /// Jogadores por time (1: duelo; 2 a 4: TDM). Sem ela (ou sem torneio
    /// nela), a de mais mapas.
    #[param(minimum = 1, maximum = 4)]
    pub team_size: Option<i16>,
    /// Só os mapas desta pessoa (`user_id`), do lado dela.
    pub player: Option<i64>,
    /// Só os mapas desta arena (slug).
    pub map: Option<String>,
    /// Só os mapas em que este campeão (slug) jogou.
    pub champion: Option<String>,
}

/// As opções dos filtros da comunidade, da modalidade mostrada.
#[derive(Serialize, ToSchema)]
pub struct TenantOptions {
    /// As modalidades (jogadores por time) com torneio iniciado, em ordem.
    pub team_sizes: Vec<i16>,
    /// Quem jogou algum mapa, por apelido.
    pub players: Vec<PersonLabel>,
    /// As arenas jogadas ou vetadas, por nome.
    pub maps: Vec<StatisticsLabel>,
    /// Os campeões jogados ou banidos, por nome.
    pub champions: Vec<StatisticsLabel>,
}

/// Os filtros aplicados na comunidade.
#[derive(Serialize, ToSchema)]
pub struct TenantFilters {
    /// A modalidade mostrada; `null` sem torneio iniciado.
    pub team_size: Option<i16>,
    pub player: Option<i64>,
    pub map: Option<String>,
    pub champion: Option<String>,
}

/// As estatísticas da comunidade numa modalidade.
#[derive(Serialize, ToSchema)]
pub struct TenantStatistics {
    pub options: TenantOptions,
    pub filters: TenantFilters,
    pub statistics: Statistics,
}

/// Filtros de `GET /tenants/{slug}/tournaments/{tournament}/statistics`. O
/// filtro que não vale no torneio (fase sem jogo, time que não jogou, mapa ou
/// campeão que não aparece) é ignorado, sem erro: `filters` diz o que foi
/// aplicado.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TournamentStatisticsQuery {
    /// Só esta fase (a posição, de 1 em diante). Sem ela, o torneio inteiro.
    #[param(minimum = 1)]
    pub stage: Option<i16>,
    /// Só os mapas deste time (ou, no duelo, do jogador) de `options.teams`.
    pub team: Option<i64>,
    /// Só os mapas desta arena (slug).
    pub map: Option<String>,
    /// Só os mapas em que este campeão (slug) jogou.
    pub champion: Option<String>,
}

/// As opções dos filtros do torneio. Não dependem da fase pedida.
#[derive(Serialize, ToSchema)]
pub struct TournamentOptions {
    /// As fases com algum mapa ou série decidida, em ordem.
    pub stages: Vec<i16>,
    /// Os times que jogaram (algum mapa ou série decidida), na ordem do seed.
    pub teams: Vec<Team>,
    /// As arenas jogadas ou vetadas, por nome.
    pub maps: Vec<StatisticsLabel>,
    /// Os campeões jogados ou banidos, por nome.
    pub champions: Vec<StatisticsLabel>,
}

/// Os filtros aplicados no torneio.
#[derive(Serialize, ToSchema)]
pub struct TournamentFilters {
    /// A fase mostrada; `null`: o torneio inteiro.
    pub stage: Option<i16>,
    pub team: Option<i64>,
    pub map: Option<String>,
    pub champion: Option<String>,
}

/// As estatísticas de um torneio.
#[derive(Serialize, ToSchema)]
pub struct TournamentStatistics {
    pub options: TournamentOptions,
    pub filters: TournamentFilters,
    pub statistics: Statistics,
}

/// Filtros de `GET /tenants/{slug}/members/{user_id}/statistics`. O filtro
/// que não vale (mapa ou campeão fora das séries dele) é ignorado, sem erro.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct MemberStatisticsQuery {
    /// Jogadores por time (1: duelo; 2 a 4: TDM). Sem ela (ou sem mapa dele
    /// nela), a de mais mapas dele.
    #[param(minimum = 1, maximum = 4)]
    pub team_size: Option<i16>,
    /// Só os mapas desta arena (slug).
    pub map: Option<String>,
    /// Só os mapas em que ele jogou este campeão (slug).
    pub champion: Option<String>,
}

/// As opções dos filtros do membro, das séries dele na modalidade mostrada.
#[derive(Serialize, ToSchema)]
pub struct MemberOptions {
    /// As modalidades em que ele jogou algum mapa, em ordem.
    pub team_sizes: Vec<i16>,
    /// As arenas que ele jogou ou que foram vetadas nas séries dele, por nome.
    pub maps: Vec<StatisticsLabel>,
    /// Os campeões que ele jogou ou que foram banidos nas séries dele, por nome.
    pub champions: Vec<StatisticsLabel>,
}

/// Os filtros aplicados no membro.
#[derive(Serialize, ToSchema)]
pub struct MemberFilters {
    /// A modalidade mostrada; `null` sem mapa jogado.
    pub team_size: Option<i16>,
    pub map: Option<String>,
    pub champion: Option<String>,
}

/// As estatísticas de um membro numa modalidade: as da comunidade com ele
/// como filtro de jogador (sem os líderes).
#[derive(Serialize, ToSchema)]
pub struct MemberStatistics {
    pub options: MemberOptions,
    pub filters: MemberFilters,
    pub statistics: Statistics,
}
