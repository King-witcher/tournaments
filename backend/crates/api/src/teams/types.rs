use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Um time do torneio: quem ocupa um lado da chave. No duelo, o time de um
/// jogador, sem nome (a tela mostra o apelido dele).
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct Team {
    pub id: i64,
    /// Nome do time; `null` no duelo e nos times sem nome (a tela mostra o
    /// apelido do jogador no duelo, `solo`, ou "Time de {capitão}").
    pub name: Option<String>,
    /// Time de um jogador só (o duelo): o nome é o apelido dele. No TDM,
    /// `false` mesmo com um jogador só.
    pub solo: bool,
    /// Posição no seeding (1 = melhor); `null` sem seed. Depois de iniciar,
    /// 1..N entre os times da chave.
    pub seed: Option<i32>,
    /// `user_id` do capitão, um dos `members` (no duelo, o único); no TDM
    /// desistido, o de quando desistiu, que pode ter ido para outro time.
    pub captain: i64,
    /// O apelido do capitão quando ele não é do time (o TDM desistido cujo
    /// capitão foi para outro time, ou que ficou sem jogadores): a tela mostra
    /// "Time de {capitão}" com ele, o nome de quando desistiu. Nos outros,
    /// `null`.
    pub former_captain: Option<String>,
    /// Desistiu do torneio em andamento: as partidas prontas dele viram W.O.
    /// para o adversário.
    pub withdrawn: bool,
    /// Os jogadores: o capitão primeiro, depois na ordem de inscrição.
    pub members: Vec<TeamMember>,
}

/// Um jogador de um time.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct TeamMember {
    pub user_id: i64,
    /// Apelido no tenant; vazio quando a conta foi excluída (a tela mostra
    /// "Conta excluída").
    pub nickname: String,
    pub avatar_url: Option<String>,
    /// Saiu da comunidade (ou foi removido); continua no time como histórico.
    /// O time sem nenhum jogador na comunidade está fora do torneio.
    pub left: bool,
}

#[derive(Deserialize, ToSchema)]
pub struct SeedingOrder {
    /// Todos os times elegíveis, cada um uma vez, do seed 1 em diante.
    pub team_ids: Vec<i64>,
}

/// `{tournament}` e `{team}` de
/// `/tenants/{slug}/tournaments/{tournament}/teams/{team}` (o slug do tenant
/// fica com `TenantMember`).
#[derive(Deserialize)]
pub struct TeamPath {
    pub tournament: String,
    /// Id do time.
    pub team: i64,
}

/// A formação dos times de um torneio: os times e quem está sem time (os
/// reservas). No duelo, cada inscrito é um time de um e não há reservas.
#[derive(Serialize, ToSchema)]
pub struct TeamFormation {
    /// Jogadores por time (1 no duelo).
    pub team_size: i32,
    /// O torneio tem check-in: só quem fez entra num time que vai para a
    /// chave.
    pub has_check_in: bool,
    /// Os times, pelo seed e, sem seed, na ordem de criação.
    pub teams: Vec<Team>,
    /// Os inscritos sem time, na ordem de inscrição (no TDM em andamento,
    /// também quem foi substituído ou tirado do time para a reserva).
    pub reserves: Vec<FormationPlayer>,
    /// Quem saiu do torneio em andamento, na ordem de inscrição: sem time,
    /// fora dos reservas e de toda substituição.
    pub dropped: Vec<FormationPlayer>,
    /// `user_id` de quem fez check-in, entre todos os inscritos.
    pub checked_in: Vec<i64>,
    /// `user_id` de todos os inscritos, na ordem de inscrição: a tela reproduz
    /// a capitania automática e a ordem dos jogadores no rascunho.
    pub registration_order: Vec<i64>,
}

/// Um inscrito sem time.
#[derive(Serialize, ToSchema)]
pub struct FormationPlayer {
    pub user_id: i64,
    /// Apelido no tenant; vazio quando a conta foi excluída.
    pub nickname: String,
    pub avatar_url: Option<String>,
    /// Saiu da comunidade (ou foi removido).
    pub left: bool,
}

/// Como sortear os times.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DrawMethod {
    /// Aleatório: os jogadores embaralhados pela seed; o capitão, sorteado.
    Random,
    /// Balanceado: times de rating médio o mais parecido possível, pelo rating
    /// da comunidade (o inicial para quem não tem; empates pela seed); o
    /// capitão é o de maior rating.
    Balanced,
}

#[derive(Deserialize, ToSchema)]
pub struct DrawTeams {
    pub method: DrawMethod,
}

/// A formação inteira, salva de uma vez: quem não aparece em nenhum time fica
/// de reserva, e o time existente que não aparece (ou vem vazio) some.
#[derive(Deserialize, ToSchema)]
pub struct FormationDraft {
    pub teams: Vec<DraftTeam>,
}

/// Um time da formação salva.
#[derive(Deserialize, ToSchema)]
pub struct DraftTeam {
    /// Id de um time do torneio, que guarda o nome e o seed; sem id, um time
    /// novo.
    #[serde(default)]
    pub id: Option<i64>,
    /// Os `user_id`, todos inscritos, sem repetir e no máximo o tamanho do
    /// time.
    pub members: Vec<i64>,
    /// `user_id` do capitão, um dos `members`. Pode faltar só no time vazio.
    #[serde(default)]
    pub captain: Option<i64>,
}

/// Campos ausentes não mudam.
#[derive(Deserialize, ToSchema)]
pub struct UpdateTeam {
    /// 1 a 40 caracteres, único no torneio sem diferenciar maiúsculas;
    /// `null` (ou vazio) tira o nome (a tela mostra "Time de {capitão}").
    /// O organizador e o capitão, até o torneio encerrar.
    #[serde(default, deserialize_with = "crate::shared::nullable")]
    #[schema(value_type = Option<String>)]
    pub name: Option<Option<String>>,
    /// `user_id` do novo capitão, um jogador do time. Só o organizador, até
    /// o torneio encerrar.
    pub captain: Option<i64>,
}

/// Para onde vai o jogador tirado do time sem substituto.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RemovalDestination {
    /// Fica inscrito, sem time: entra de novo numa substituição.
    Reserve,
    /// Sai do torneio: continua inscrito, como histórico, mas não é reserva
    /// nem volta a um time.
    Dropped,
}

/// Tirar um jogador do time durante o torneio, sem pôr ninguém no lugar.
#[derive(Deserialize, ToSchema)]
pub struct PlayerRemoval {
    /// `user_id` de um jogador do time (pode ter saído da comunidade).
    pub player: i64,
    pub destination: RemovalDestination,
}

/// Juntar outro time da chave a este durante o torneio: os jogadores
/// escolhidos vêm para cá e o outro time desiste.
#[derive(Deserialize, ToSchema)]
pub struct TeamMerge {
    /// Id do outro time: da chave, sem desistência, diferente deste.
    pub from: i64,
    /// `user_id` de quem vem, jogadores do outro time que continuam na
    /// comunidade: pelo menos um, e no máximo as vagas deste time (o tamanho
    /// menos os jogadores dele na comunidade).
    pub players: Vec<i64>,
}

/// Troca de um jogador do time durante o torneio.
#[derive(Deserialize, ToSchema)]
pub struct Substitution {
    /// Quem sai: um jogador do time (pode ter saído da comunidade). Fica
    /// inscrito, sem time.
    pub out: i64,
    /// Quem entra: um reserva (inscrito sem time, que não saiu do torneio)
    /// ou outro membro ativo da comunidade, que fica inscrito já no time.
    #[serde(rename = "in")]
    pub sub: i64,
}

/// Um membro que a organização põe de reserva com o torneio em andamento.
#[derive(Deserialize, ToSchema)]
pub struct AddReserve {
    /// `user_id` de um membro ativo fora dos times: não inscrito, ou que
    /// saiu do torneio.
    pub user_id: i64,
}
