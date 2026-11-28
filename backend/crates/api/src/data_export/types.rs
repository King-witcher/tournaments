//! O arquivo da cópia dos dados: um objeto com uma lista por assunto, as
//! chaves em inglês. De outras pessoas, só o que explica o registro (o nome
//! da comunidade e do torneio, o adversário pelo apelido).

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

/// Tudo o que o banco guarda sobre a conta de quem pede.
#[derive(Serialize, ToSchema)]
pub struct DataExport {
    /// O que é o arquivo, numa frase, no idioma da conta.
    pub about: String,
    pub generated_at: DateTime<Utc>,
    /// Até quando valem os links das imagens guardadas em privado (capturas
    /// de tela, anexos de chamados e de feedback); nulo sem nenhuma.
    pub private_links_valid_until: Option<DateTime<Utc>>,
    pub account: ExportAccount,
    pub sign_in: ExportSignIn,
    pub sessions: Vec<ExportSession>,
    /// O registro das ações da conta (entradas, senha, email, logins), o
    /// mesmo da página Atividade, por 1 ano.
    pub account_activity: Vec<ExportAccountEvent>,
    /// O que a pessoa fez nas comunidades e na administração e foi para o
    /// registro de auditoria.
    pub other_actions: Vec<ExportAction>,
    pub communities: Vec<ExportCommunity>,
    pub rating_history: Vec<ExportRatingChange>,
    pub tournaments: Vec<ExportTournament>,
    pub matches: Vec<ExportMatch>,
    pub games: Vec<ExportGame>,
    /// Os eventos das séries em que a pessoa agiu (envio, confirmação,
    /// contestação, W.O.), com o comentário que ela escreveu.
    pub match_history: Vec<ExportMatchEvent>,
    pub veto_choices: Vec<ExportVetoChoice>,
    pub screenshots: Vec<ExportScreenshot>,
    pub tickets: Vec<ExportTicket>,
    pub ticket_messages: Vec<ExportTicketMessage>,
    pub feedback: Vec<ExportFeedback>,
    /// Cada arquivo que a pessoa enviou e o site registrou (foto, logo,
    /// capas, imagens das regras, capturas, anexos): quando, de qual IP e
    /// navegador e quando o arquivo saiu.
    pub uploads: Vec<ExportUpload>,
    pub notifications: Vec<ExportNotification>,
    pub push_subscriptions: Vec<ExportPushSubscription>,
    pub veto_rooms: Vec<ExportVetoRoom>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportAccount {
    pub display_name: String,
    /// `pt`, `es` ou `en`.
    pub locale: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    /// Nulo: conta de antes dos Termos de uso.
    pub terms_accepted_at: Option<DateTime<Utc>>,
    /// A foto enviada.
    pub photo_url: Option<String>,
    /// O avatar do Discord, atualizado a cada entrada por ele.
    pub discord_avatar_url: Option<String>,
    /// A data da exclusão agendada; nulo sem exclusão.
    pub deletion_scheduled_for: Option<DateTime<Utc>>,
    pub site_admin: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ExportSignIn {
    /// Quando a senha atual foi criada; nulo sem senha. A senha em si nunca
    /// é guardada, só um código que não permite recuperá-la, e não sai aqui.
    pub password_set_at: Option<DateTime<Utc>>,
    pub providers: Vec<ExportProvider>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportProvider {
    /// `discord` ou `google`.
    pub provider: String,
    /// O identificador da conta no provedor.
    pub account_id: String,
    pub linked_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportSession {
    pub browser: Option<String>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// A sessão que pediu o arquivo.
    pub current: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ExportAccountEvent {
    /// O código da ação (`account.signed_in`).
    pub action: String,
    pub at: DateTime<Utc>,
    pub ip: Option<String>,
    pub browser: Option<String>,
    /// O complemento da ação (`method`, `provider`), sem endereços.
    #[schema(value_type = Object)]
    pub details: Value,
}

#[derive(Serialize, ToSchema)]
pub struct ExportAction {
    pub action: String,
    pub at: DateTime<Utc>,
    /// O nome da comunidade e do torneio no momento.
    pub community: Option<String>,
    pub tournament: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportCommunity {
    pub name: String,
    pub url: String,
    /// `owner`, `organizer` ou `player`.
    pub role: String,
    pub nickname: String,
    pub joined_at: DateTime<Utc>,
    /// Nulo: ainda é membro.
    pub left_at: Option<DateTime<Utc>>,
    /// Saiu porque a organização tirou.
    pub removed: bool,
    /// Nulo: sem partida que conte para o rating.
    pub rating: Option<ExportRating>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportRating {
    pub rating: i32,
    pub games: i32,
    pub wins: i32,
    pub losses: i32,
    pub last_game_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportRatingChange {
    pub community: String,
    pub at: DateTime<Utc>,
    pub delta: i32,
    pub rating_after: i32,
    /// Nulo: ajuste da organização, não partida.
    pub won: Option<bool>,
    pub adjustment_reason: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportTournament {
    pub community: String,
    pub tournament: String,
    pub url: String,
    pub status: String,
    pub registered_at: DateTime<Utc>,
    pub checked_in_at: Option<DateTime<Utc>>,
    /// O nome do time; nulo no duelo e no time sem nome.
    pub team: Option<String>,
    pub captain: bool,
    pub withdrawn_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportMatch {
    pub community: String,
    pub tournament: String,
    /// A fase (1 é a primeira).
    pub stage: i16,
    /// A série na chave (`wb-1-1`).
    #[serde(rename = "match")]
    pub match_key: String,
    pub best_of: i16,
    /// O time adversário, ou o apelido do capitão dele.
    pub opponent: Option<String>,
    /// `pending`, `contested` ou `confirmed`.
    pub status: String,
    pub your_maps: Option<i16>,
    pub opponent_maps: Option<i16>,
    /// Nulo: sem vencedor (pendente ou empate).
    pub won: Option<bool>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportGame {
    pub community: String,
    pub tournament: String,
    pub stage: i16,
    #[serde(rename = "match")]
    pub match_key: String,
    pub number: i16,
    pub map: Option<String>,
    pub status: String,
    pub your_frags: Option<i16>,
    pub opponent_frags: Option<i16>,
    pub won: bool,
    pub reported_at: DateTime<Utc>,
    pub reported_by_you: bool,
    pub contested_by_you: bool,
    /// O comentário da sua contestação.
    pub contest_comment: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportMatchEvent {
    pub community: String,
    pub tournament: String,
    pub stage: i16,
    #[serde(rename = "match")]
    pub match_key: String,
    /// O mapa, nos eventos de um mapa.
    pub game: Option<i16>,
    /// `reported`, `confirmed`, `contested`, `walkover`...
    pub kind: String,
    pub comment: Option<String>,
    pub at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportVetoChoice {
    pub community: String,
    pub tournament: String,
    pub stage: i16,
    #[serde(rename = "match")]
    pub match_key: String,
    pub game: Option<i16>,
    /// `ready`, `ban`, `pick`, `vote`, `undo_request`...
    pub kind: String,
    pub map: Option<String>,
    pub champion: Option<String>,
    pub at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportScreenshot {
    pub community: String,
    pub tournament: String,
    pub stage: i16,
    #[serde(rename = "match")]
    pub match_key: String,
    pub game: i16,
    pub uploaded_at: DateTime<Utc>,
    /// Link privado, até `private_links_valid_until`; nulo com o
    /// armazenamento desligado.
    pub url: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportTicket {
    pub community: String,
    pub tournament: String,
    pub number: i32,
    pub title: String,
    /// `open` ou `closed`.
    pub status: String,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportTicketMessage {
    pub community: String,
    pub tournament: String,
    pub ticket: i32,
    pub at: DateTime<Utc>,
    pub text: String,
    /// Links privados das imagens, até `private_links_valid_until`.
    pub images: Vec<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportFeedback {
    pub at: DateTime<Utc>,
    pub title: String,
    /// Nulo: só o título.
    pub message: Option<String>,
    /// A página em que a pessoa estava.
    pub page: String,
    pub locale: String,
    pub browser: String,
    pub window_width: Option<i32>,
    pub window_height: Option<i32>,
    /// `light` ou `dark`.
    pub theme: String,
    /// Links privados das imagens, até `private_links_valid_until`.
    pub images: Vec<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportUpload {
    /// `avatar`, `logo`, `tenant_cover`, `tournament_cover`, `rules`,
    /// `screenshot`, `ticket` ou `feedback`.
    pub kind: String,
    /// O nome do arquivo no armazenamento.
    pub file: String,
    pub size: i32,
    pub content_type: String,
    /// O endereço da comunidade e do torneio quando foi enviado.
    pub community: Option<String>,
    pub tournament: Option<String>,
    pub ip: Option<String>,
    pub browser: Option<String>,
    pub at: DateTime<Utc>,
    /// Quando o arquivo deixou de ser usado e saiu do armazenamento; nulo:
    /// ainda está lá.
    pub released_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportNotification {
    pub at: DateTime<Utc>,
    pub read_at: Option<DateTime<Utc>>,
    /// O aviso como foi gravado: o código, os parâmetros e a página.
    #[schema(value_type = Object)]
    pub notice: Value,
}

#[derive(Serialize, ToSchema)]
pub struct ExportPushSubscription {
    /// O endereço que o navegador gerou para receber as notificações.
    pub endpoint: String,
    pub locale: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct ExportVetoRoom {
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub team_size: i16,
    pub best_of: i16,
}
