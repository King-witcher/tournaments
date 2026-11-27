use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::ImageType;

/// O que o front precisa saber das imagens antes de abrir o formulário.
#[derive(Serialize, ToSchema)]
pub struct TicketSettings {
    /// O bucket está configurado. Sem ele, os chamados vão sem imagens.
    pub images: bool,
    /// Tamanho máximo de uma imagem, em bytes.
    #[schema(example = 2097152)]
    pub max_bytes: u32,
    /// Imagens por mensagem.
    #[schema(example = 4)]
    pub max_images: u8,
    pub content_types: Vec<ImageType>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Open,
    Closed,
}

impl TicketStatus {
    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "open" => Some(Self::Open),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }
}

/// Uma pessoa do chamado: quem abriu, quem assumiu, quem escreveu.
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct TicketPerson {
    pub user_id: i64,
    /// Apelido na comunidade.
    pub nickname: String,
}

/// Um chamado na lista.
#[derive(Serialize, ToSchema)]
pub struct TicketSummary {
    /// O número no torneio (#12).
    pub number: i32,
    pub title: String,
    pub status: TicketStatus,
    /// Quem abriu; `null` se a conta não existe mais.
    pub author: Option<TicketPerson>,
    /// Quem vê abriu este chamado.
    pub mine: bool,
    /// Quem da organização assumiu; `null` sem ninguém.
    pub assignee: Option<TicketPerson>,
    pub created_at: DateTime<Utc>,
    /// A última mensagem.
    pub last_message_at: DateTime<Utc>,
    /// A última mensagem é de quem abriu.
    pub last_message_by_author: bool,
}

/// Os chamados do torneio que quem vê alcança: a organização vê todos; os
/// outros, só os que abriram. Abertos primeiro; em cada grupo, da última
/// mensagem mais recente à mais antiga.
#[derive(Serialize, ToSchema)]
pub struct TicketList {
    /// Quem vê é da organização (vê todos e assume).
    pub organizer: bool,
    pub tickets: Vec<TicketSummary>,
}

/// Uma imagem de uma mensagem.
#[derive(Serialize, ToSchema)]
pub struct TicketImage {
    pub id: i64,
    /// Endereço assinado da imagem, que expira (em pelo menos uma hora).
    pub url: String,
    pub content_type: ImageType,
}

#[derive(Serialize, ToSchema)]
pub struct TicketMessage {
    pub id: i64,
    /// Quem escreveu; `null` se a conta não existe mais.
    pub author: Option<TicketPerson>,
    /// Escrita por quem abriu o chamado (senão, pela organização).
    pub by_author: bool,
    pub body: String,
    pub created_at: DateTime<Utc>,
    /// Na ordem em que foram enviadas. Vazia sem o bucket configurado.
    pub images: Vec<TicketImage>,
}

/// A série de onde o chamado foi aberto (só a organização vê).
#[derive(Serialize, ToSchema)]
pub struct TicketSeries {
    /// A partida: `wb-1-3`; da fase 2 em diante, com o prefixo da fase
    /// (`s2-pl-1-1`).
    pub key: String,
    /// Eliminação simples (o código curto da partida não diz a chave).
    pub single: bool,
}

/// O que quem vê pode fazer no chamado agora.
#[derive(Serialize, ToSchema)]
pub struct TicketActions {
    pub reply: bool,
    /// Assumir: da organização, aberto e sem ninguém assumido.
    pub assign: bool,
    /// Liberar: quem assumiu, aberto.
    pub release: bool,
    pub close: bool,
    pub reopen: bool,
}

#[derive(Serialize, ToSchema)]
pub struct Ticket {
    pub number: i32,
    pub title: String,
    pub status: TicketStatus,
    pub author: Option<TicketPerson>,
    pub mine: bool,
    pub assignee: Option<TicketPerson>,
    pub assigned_at: Option<DateTime<Utc>>,
    /// Quem fechou; `null` aberto ou com a conta excluída.
    pub closed_by: Option<TicketPerson>,
    pub closed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    /// Só para a organização; `null` para quem abriu ou sem série.
    pub series: Option<TicketSeries>,
    /// A conversa, da primeira mensagem (a descrição) à mais recente.
    pub messages: Vec<TicketMessage>,
    pub can: TicketActions,
}

/// Chamado novo: título, descrição, as imagens já enviadas ao bucket
/// (`POST .../tickets/uploads`) e, pelo "Relatar problema" da série, a série.
#[derive(Deserialize, ToSchema)]
pub struct NewTicket {
    #[schema(example = "Adversário não aparece")]
    pub title: String,
    pub body: String,
    /// O `id` de cada upload, na ordem.
    #[serde(default)]
    pub images: Vec<i64>,
    /// A partida: `wb-1-3`; da fase 2 em diante, `s2-pl-1-1`.
    #[serde(default, rename = "match")]
    pub match_key: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct TicketCreated {
    pub number: i32,
}

/// Mensagem nova no chamado, com as imagens já enviadas ao bucket.
#[derive(Deserialize, ToSchema)]
pub struct NewTicketMessage {
    pub body: String,
    #[serde(default)]
    pub images: Vec<i64>,
}

/// O arquivo que o navegador vai mandar.
#[derive(Deserialize, ToSchema)]
pub struct NewTicketUpload {
    pub content_type: ImageType,
    /// Tamanho exato, em bytes (o bucket recusa outro).
    #[schema(example = 245_000)]
    pub size: u32,
}

/// Para onde mandar o arquivo: `PUT url` com o `Content-Type` dado e
/// `If-None-Match: *`, antes de `expires_at`; depois, o `id` vai em `images`
/// do chamado ou da mensagem.
#[derive(Serialize, ToSchema)]
pub struct TicketUpload {
    pub id: i64,
    pub url: String,
    pub content_type: ImageType,
    pub expires_at: DateTime<Utc>,
}

/// `{tournament}` e `{ticket}` de `.../tickets/{ticket}`.
#[derive(Deserialize)]
pub struct TicketPath {
    pub tournament: String,
    pub ticket: i32,
}
