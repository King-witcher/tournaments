use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::shared::{ImageType, Locale};

/// O que o formulário de feedback precisa saber antes de abrir.
#[derive(Serialize, ToSchema)]
pub struct FeedbackSettings {
    /// O bucket está configurado: dá para anexar imagens. Sem ele, só o texto.
    pub images_enabled: bool,
    /// Imagens por feedback.
    #[schema(example = 3)]
    pub max_images: u8,
    /// Tamanho máximo de uma imagem, em bytes.
    #[schema(example = 2097152)]
    pub max_bytes: u32,
    /// Caracteres do título.
    #[schema(example = 120)]
    pub max_title: u32,
    /// Caracteres do texto.
    #[schema(example = 5000)]
    pub max_message: u32,
    pub content_types: Vec<ImageType>,
}

#[derive(Deserialize, ToSchema)]
pub struct NewFeedbackUpload {
    pub content_type: ImageType,
    /// Tamanho do arquivo em bytes, de 1 a `max_bytes`.
    pub size: u32,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackUpload {
    /// O que vai em `images` no envio do feedback.
    pub id: i64,
    /// URL assinada do PUT ao bucket.
    pub url: String,
    /// O `Content-Type` do PUT, que a URL assinou.
    pub content_type: ImageType,
    pub expires_at: DateTime<Utc>,
}

/// O tema da tela de quem mandou.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_db(value: &str) -> Self {
        if value == "dark" {
            Self::Dark
        } else {
            Self::Light
        }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct NewFeedback {
    /// O título, de 1 a `max_title` caracteres, numa linha.
    pub title: String,
    /// O texto, até `max_message` caracteres. Ausente, `null` ou só espaços:
    /// sem texto.
    #[serde(default)]
    pub message: Option<String>,
    /// A página de onde foi mandado (`location.pathname`, com o idioma ou
    /// sem). A comunidade e o torneio dela saem daqui; o token da sala de
    /// veto não é guardado.
    #[schema(example = "/pt/quake-br/copa/bracket")]
    pub path: String,
    pub locale: Locale,
    pub viewport_width: Option<u32>,
    pub viewport_height: Option<u32>,
    pub theme: Theme,
    /// Os `id` dos uploads (`POST /feedback/uploads`) já mandados ao bucket,
    /// na ordem; até `max_images`.
    #[serde(default)]
    pub images: Vec<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct SentFeedback {
    pub id: i64,
}

/// O estado do tratamento: novo, visto (alguém abriu), resolvido e
/// arquivado.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackStatus {
    New,
    Seen,
    Resolved,
    Archived,
}

impl FeedbackStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Seen => "seen",
            Self::Resolved => "resolved",
            Self::Archived => "archived",
        }
    }

    pub fn from_db(value: &str) -> Self {
        match value {
            "new" => Self::New,
            "resolved" => Self::Resolved,
            "archived" => Self::Archived,
            _ => Self::Seen,
        }
    }
}

/// Quais feedbacks a lista mostra.
#[derive(Deserialize, ToSchema, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackFilter {
    /// Novos e vistos (o padrão).
    #[default]
    Open,
    New,
    Seen,
    Resolved,
    Archived,
    /// Todos, com os resolvidos e os arquivados.
    All,
}

impl FeedbackFilter {
    /// Os estados que entram.
    pub fn statuses(self) -> Vec<String> {
        let list: &[FeedbackStatus] = match self {
            Self::Open => &[FeedbackStatus::New, FeedbackStatus::Seen],
            Self::New => &[FeedbackStatus::New],
            Self::Seen => &[FeedbackStatus::Seen],
            Self::Resolved => &[FeedbackStatus::Resolved],
            Self::Archived => &[FeedbackStatus::Archived],
            Self::All => &[
                FeedbackStatus::New,
                FeedbackStatus::Seen,
                FeedbackStatus::Resolved,
                FeedbackStatus::Archived,
            ],
        };
        list.iter().map(|s| s.as_str().to_owned()).collect()
    }
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct FeedbackQuery {
    /// Sem ele, `open` (novos e vistos).
    #[param(inline)]
    pub status: Option<FeedbackFilter>,
    /// Página, de 1 em diante. Sem ela, 1.
    #[param(minimum = 1)]
    pub page: Option<i64>,
}

/// Uma pessoa no feedback (quem mandou, quem assumiu).
#[derive(Serialize, ToSchema, Debug, Clone)]
pub struct FeedbackPerson {
    pub user_id: i64,
    /// O nome exibido; vazio é o marcador de conta excluída.
    pub display_name: String,
    /// O avatar: a foto enviada ou, sem ela, o do Discord. Nulo sem nenhum
    /// (e na conta excluída).
    pub avatar_url: Option<String>,
}

/// A comunidade ou o torneio da página.
#[derive(Serialize, ToSchema)]
pub struct FeedbackPlace {
    pub slug: String,
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackSummary {
    pub id: i64,
    pub title: String,
    pub status: FeedbackStatus,
    /// `null`: a conta foi excluída.
    pub author: Option<FeedbackPerson>,
    pub assignee: Option<FeedbackPerson>,
    pub images: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackPage {
    /// Quantos o filtro acha, em todas as páginas.
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Do mais novo ao mais antigo.
    pub items: Vec<FeedbackSummary>,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackAuthor {
    pub user_id: i64,
    /// Vazio: o marcador de conta excluída.
    pub display_name: String,
    /// O avatar, como em `FeedbackPerson`.
    pub avatar_url: Option<String>,
    /// É membro ativo da comunidade do contexto: o nome leva à página dele
    /// lá.
    pub member_of_tenant: bool,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackContext {
    /// A página, sem o idioma.
    pub path: String,
    pub locale: Locale,
    pub user_agent: String,
    pub viewport_width: Option<i32>,
    pub viewport_height: Option<i32>,
    pub theme: Theme,
    pub tenant: Option<FeedbackPlace>,
    pub tournament: Option<FeedbackPlace>,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackImage {
    pub id: i64,
    /// Endereço assinado da imagem, que expira (em pelo menos uma hora).
    pub url: String,
    pub content_type: ImageType,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackDetail {
    pub id: i64,
    pub title: String,
    /// `null`: só o título.
    pub message: Option<String>,
    pub status: FeedbackStatus,
    /// A nota interna de quem trata.
    pub note: Option<String>,
    /// `null`: a conta foi excluída.
    pub author: Option<FeedbackAuthor>,
    pub assignee: Option<FeedbackPerson>,
    pub context: FeedbackContext,
    /// Na ordem do envio. Vazia sem o bucket configurado (veja
    /// `image_count`).
    pub images: Vec<FeedbackImage>,
    pub image_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize, ToSchema)]
pub struct FeedbackStatusBody {
    pub status: FeedbackStatus,
}

#[derive(Deserialize, ToSchema)]
pub struct FeedbackNoteBody {
    /// `null` ou vazio tira a nota.
    pub note: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct FeedbackAssignment {
    pub assignee: FeedbackPerson,
}

#[derive(Deserialize)]
pub struct FeedbackPath {
    pub id: i64,
}
