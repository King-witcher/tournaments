use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::tournaments::{NameTranslation, TournamentStatus};

/// O que espera a organização nas comunidades em que quem vê é organizer ou
/// owner ativo. Para quem não organiza nenhuma, as listas vêm vazias.
#[derive(Serialize, ToSchema)]
pub struct Organizing {
    /// Mapas contestados esperando a organização, do que espera há mais
    /// tempo ao mais recente.
    pub contested: Vec<ContestedGame>,
    /// Torneios na inscrição ou no check-in com o início marcado já passado,
    /// do início mais antigo ao mais recente.
    pub start_due: Vec<StartDue>,
    /// Torneios com um empate do fim da fase esperando a decisão da
    /// organização, do que espera há mais tempo ao mais recente.
    pub pending_ties: Vec<PendingTies>,
    /// Torneios com uma fase pronta para iniciar (a anterior terminou), do
    /// que espera há mais tempo ao mais recente.
    pub stage_due: Vec<StageDue>,
    /// Times da chave no TDM em andamento, sem desistência, com menos
    /// jogadores ativos que o tamanho e que a organização não manteve assim,
    /// do desfalcado há mais tempo ao mais recente.
    pub shorthanded: Vec<ShorthandedTeam>,
    /// Chamados abertos sem ninguém da organização assumido e os assumidos por
    /// quem vê com a última mensagem de quem abriu, do que espera há mais tempo
    /// ao mais recente. Os que quem vê abriu ficam de fora.
    pub tickets: Vec<PendingTicket>,
}

/// O torneio de um item: a comunidade, o endereço e o nome.
#[derive(Serialize, ToSchema)]
pub struct PendingTournament {
    pub tenant_slug: String,
    pub tenant_name: String,
    pub slug: String,
    /// No idioma original.
    pub name: String,
    /// Nome nas traduções que existem.
    pub translations: Vec<NameTranslation>,
}

/// Um mapa contestado: resolve-se na página da partida
/// (`/{tenant}/{torneio}/matches/{key}`).
#[derive(Serialize, ToSchema)]
pub struct ContestedGame {
    pub tournament: PendingTournament,
    /// A partida: `wb-1-3`, `lb-2-1`, `gf-1-1`, `rr-2-1`, `sw-3-2`, `pl-1-2`; da fase 2
    /// em diante, com o prefixo da fase (`s2-pl-1-1`).
    pub key: String,
    /// Eliminação simples (o código curto da partida não diz a chave).
    pub single: bool,
    /// Número do mapa na série.
    pub game: i16,
    /// Nome do mapa jogado; `null` em série antiga, sem detalhe por mapa.
    pub map: Option<String>,
    /// Apelido de quem contestou; `null` se a conta não existe mais.
    pub contested_by: Option<String>,
    /// Apelido de quem enviou a partida contestada; `null` se a conta não
    /// existe mais.
    pub reported_by: Option<String>,
    pub contested_at: DateTime<Utc>,
}

/// Um torneio cujas séries acabaram com empate na classificação esperando a
/// organização: resolve-se na aba Classificação
/// (`/{tenant}/{torneio}/standings`).
#[derive(Serialize, ToSchema)]
pub struct PendingTies {
    pub tournament: PendingTournament,
    /// Desde quando espera.
    pub since: DateTime<Utc>,
}

/// Um torneio com uma fase pronta para iniciar: a anterior terminou e ela não
/// começou. Resolve-se na Visão geral (`/{tenant}/{torneio}`), iniciando a
/// fase (ou abrindo o check-in dela).
#[derive(Serialize, ToSchema)]
pub struct StageDue {
    pub tournament: PendingTournament,
    /// A fase pronta para iniciar, de 2 em diante.
    pub stage: u16,
    /// Desde quando: o fim da fase anterior.
    pub since: DateTime<Utc>,
}

/// Um torneio cujo início marcado chegou sem ele ser iniciado: resolve-se no
/// torneio (`/{tenant}/{torneio}`), iniciando ou mudando a data.
#[derive(Serialize, ToSchema)]
pub struct StartDue {
    pub tournament: PendingTournament,
    /// `registration` ou `check_in`.
    pub status: TournamentStatus,
    pub starts_at: DateTime<Utc>,
    /// Com check-in, só quem fez entra na chave; sem, todos os inscritos.
    pub has_check_in: bool,
    /// Inscritos.
    pub registered: i64,
    /// Inscritos com check-in feito.
    pub checked_in: i64,
}

/// Um chamado esperando quem vê: resolve-se na página dele
/// (`/{tenant}/{torneio}/tickets/{número}`).
#[derive(Serialize, ToSchema)]
pub struct PendingTicket {
    pub tournament: PendingTournament,
    /// O número no torneio.
    pub number: i32,
    pub title: String,
    /// Apelido de quem abriu; `null` se a conta não existe mais.
    pub author: Option<String>,
    /// Quem vê assumiu, e a última mensagem é de quem abriu (ou ele reabriu
    /// depois dela); senão, ninguém assumiu.
    pub assigned_to_me: bool,
    /// Quem abriu reabriu o chamado depois da última mensagem.
    pub reopened: bool,
    /// A última mensagem ou, se depois dela, a reabertura por quem abriu.
    pub since: DateTime<Utc>,
}

/// Um time da chave desfalcado: resolve-se na seção Times
/// (`/{tenant}/{torneio}/teams`), com uma substituição, ou mantendo-o assim
/// (`POST .../teams/{team}/shorthanded`).
#[derive(Serialize, ToSchema)]
pub struct ShorthandedTeam {
    pub tournament: PendingTournament,
    /// Id do time.
    pub team: i64,
    /// Nome do time; `null` sem nome (a tela mostra "Time de {capitão}").
    pub name: Option<String>,
    /// Apelido do capitão; vazio se a conta não existe mais.
    pub captain: String,
    /// Jogadores no time que continuam na comunidade.
    pub active: i64,
    /// Jogadores por time.
    pub team_size: i32,
    /// Reservas que podem entrar numa substituição (inscritos sem time, na
    /// comunidade, que não saíram do torneio).
    pub reserves: i64,
    /// Desde quando a organização foi avisada; `null` se ainda não foi.
    pub since: Option<DateTime<Utc>>,
}
