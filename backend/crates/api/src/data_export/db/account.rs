//! A conta e o que não é de uma comunidade: logins, registro de auditoria,
//! feedback, uploads, notificações, push e salas de veto.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::data_export::types::{
    ExportAccountEvent, ExportAction, ExportNotification, ExportProvider, ExportPushSubscription,
    ExportVetoRoom,
};

/// A linha de `users`, com o nome da foto no bucket (vira URL depois).
pub struct AccountRow {
    pub display_name: String,
    pub locale: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub terms_accepted_at: Option<DateTime<Utc>>,
    pub avatar_key: Option<String>,
    pub avatar_url: Option<String>,
    pub deletion_due_at: Option<DateTime<Utc>>,
    pub is_superadmin: bool,
    pub password_set_at: Option<DateTime<Utc>>,
}

pub async fn account(conn: &mut PgConnection, user: i64) -> Result<AccountRow, sqlx::Error> {
    sqlx::query_as!(
        AccountRow,
        r#"select u.display_name, u.locale, u.email, u.created_at, u.terms_accepted_at,
                  u.avatar_key, u.avatar_url, u.deletion_due_at, u.is_superadmin,
                  p.created_at as "password_set_at?"
           from users u
           left join password_credentials p on p.user_id = u.id
           where u.id = $1"#,
        user
    )
    .fetch_one(conn)
    .await
}

pub async fn providers(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportProvider>, sqlx::Error> {
    sqlx::query_as!(
        ExportProvider,
        r#"select provider, provider_user_id as account_id, created_at as linked_at
           from user_identities where user_id = $1
           order by created_at, provider"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Os eventos de conta de que ela é o alvo, como em `/me/activity`.
pub async fn account_activity(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportAccountEvent>, sqlx::Error> {
    sqlx::query_as!(
        ExportAccountEvent,
        r#"select action, created_at as at, host(ip) as "ip?", user_agent as browser, details
           from audit_events
           where target_type = 'user' and target_id = $1 and starts_with(action, 'account.')
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// O resto do que ela fez e foi para o registro: só a ação, a data e onde.
pub async fn other_actions(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportAction>, sqlx::Error> {
    sqlx::query_as!(
        ExportAction,
        r#"select action, created_at as at, tenant_label as community,
                  tournament_label as tournament
           from audit_events
           where actor_id = $1 and not starts_with(action, 'account.')
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Um feedback, com as imagens no bucket privado (o nome, o tipo e o tamanho
/// de cada uma, na mesma ordem).
pub struct FeedbackRow {
    pub at: DateTime<Utc>,
    pub title: String,
    /// Nulo: só o título.
    pub message: Option<String>,
    pub page: String,
    pub locale: String,
    pub browser: String,
    pub window_width: Option<i32>,
    pub window_height: Option<i32>,
    pub theme: String,
    pub image_keys: Vec<String>,
    pub image_types: Vec<String>,
    pub image_sizes: Vec<i32>,
}

/// O que ela mandou, sem a nota e o responsável da administração.
pub async fn feedback(conn: &mut PgConnection, user: i64) -> Result<Vec<FeedbackRow>, sqlx::Error> {
    sqlx::query_as!(
        FeedbackRow,
        r#"select f.created_at as at, f.title, f.message, f.page_path as page, f.locale,
                  f.user_agent as browser, f.viewport_width as window_width,
                  f.viewport_height as window_height, f.theme,
                  array(select i.object_key from feedback_images i
                        where i.feedback_id = f.id order by i.position) as "image_keys!",
                  array(select i.content_type from feedback_images i
                        where i.feedback_id = f.id order by i.position) as "image_types!",
                  array(select i.size from feedback_images i
                        where i.feedback_id = f.id order by i.position) as "image_sizes!"
           from feedback f
           where f.author_id = $1
           order by f.created_at, f.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Um arquivo que ela enviou e o site registrou, com o nome no bucket.
pub struct UploadRow {
    pub kind: String,
    pub object_key: String,
    pub size: i32,
    pub content_type: String,
    pub community: Option<String>,
    pub tournament: Option<String>,
    pub ip: Option<String>,
    pub browser: Option<String>,
    pub at: DateTime<Utc>,
    pub released_at: Option<DateTime<Utc>>,
}

/// Quem enviou cada arquivo, de onde (`upload_records`, o rastro que fica
/// depois da exclusão): os dela.
pub async fn uploads(conn: &mut PgConnection, user: i64) -> Result<Vec<UploadRow>, sqlx::Error> {
    sqlx::query_as!(
        UploadRow,
        r#"select kind, object_key, size, content_type, tenant_slug as community,
                  tournament_slug as tournament, host(ip) as "ip?", user_agent as browser,
                  created_at as at, released_at
           from upload_records where user_id = $1
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}

pub async fn notifications(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportNotification>, sqlx::Error> {
    sqlx::query_as!(
        ExportNotification,
        r#"select created_at as at, read_at, notice
           from notifications where user_id = $1
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Sem as chaves de criptografia do navegador.
pub async fn push_subscriptions(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportPushSubscription>, sqlx::Error> {
    sqlx::query_as!(
        ExportPushSubscription,
        r#"select endpoint, locale, created_at, last_used_at
           from push_subscriptions where user_id = $1
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// As salas que ela criou, sem os links (são o acesso à sala).
pub async fn veto_rooms(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportVetoRoom>, sqlx::Error> {
    sqlx::query_as!(
        ExportVetoRoom,
        r#"select created_at, expires_at, team_size, best_of
           from veto_rooms where created_by = $1
           order by created_at, id"#,
        user
    )
    .fetch_all(conn)
    .await
}
