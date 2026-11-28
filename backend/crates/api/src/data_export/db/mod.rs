//! Todo o SQL da cópia: lê direto as tabelas dos outros domínios (só
//! leitura, como `ratings`), dividido em conta (`account`) e comunidades
//! (`play`). [`collect`] lê tudo numa transação só, para o arquivo ser uma
//! foto de um instante.

mod account;
mod play;

use sqlx::PgConnection;

pub use account::{AccountRow, FeedbackRow};
pub use play::{CommunityRow, ScreenshotRow, TicketMessageRow};

use super::types::{
    ExportAccountEvent, ExportAction, ExportGame, ExportMatch, ExportMatchEvent,
    ExportNotification, ExportProvider, ExportPushSubscription, ExportRatingChange, ExportTicket,
    ExportTournament, ExportUpload, ExportVetoChoice, ExportVetoRoom,
};

/// Tudo o que o banco guarda sobre a conta, ainda com os nomes das imagens
/// no lugar das URLs.
pub struct Collected {
    pub account: AccountRow,
    pub providers: Vec<ExportProvider>,
    pub account_activity: Vec<ExportAccountEvent>,
    pub other_actions: Vec<ExportAction>,
    pub communities: Vec<CommunityRow>,
    pub rating_history: Vec<ExportRatingChange>,
    pub tournaments: Vec<ExportTournament>,
    pub matches: Vec<ExportMatch>,
    pub games: Vec<ExportGame>,
    pub match_history: Vec<ExportMatchEvent>,
    pub veto_choices: Vec<ExportVetoChoice>,
    pub screenshots: Vec<ScreenshotRow>,
    pub tickets: Vec<ExportTicket>,
    pub ticket_messages: Vec<TicketMessageRow>,
    pub feedback: Vec<FeedbackRow>,
    pub uploads: Vec<ExportUpload>,
    pub notifications: Vec<ExportNotification>,
    pub push_subscriptions: Vec<ExportPushSubscription>,
    pub veto_rooms: Vec<ExportVetoRoom>,
}

/// Lê tudo de `user`, uma query por assunto, na transação de quem chama
/// (que a abre em `repeatable read`). `web` é o endereço do site, para os
/// links das comunidades e dos torneios.
pub async fn collect(
    conn: &mut PgConnection,
    user: i64,
    web: &str,
) -> Result<Collected, sqlx::Error> {
    Ok(Collected {
        account: account::account(conn, user).await?,
        providers: account::providers(conn, user).await?,
        account_activity: account::account_activity(conn, user).await?,
        other_actions: account::other_actions(conn, user).await?,
        communities: play::communities(conn, user, web).await?,
        rating_history: play::rating_history(conn, user).await?,
        tournaments: play::tournaments(conn, user, web).await?,
        matches: play::matches(conn, user).await?,
        games: play::games(conn, user).await?,
        match_history: play::match_history(conn, user).await?,
        veto_choices: play::veto_choices(conn, user).await?,
        screenshots: play::screenshots(conn, user).await?,
        tickets: play::tickets(conn, user).await?,
        ticket_messages: play::ticket_messages(conn, user).await?,
        feedback: account::feedback(conn, user).await?,
        uploads: account::uploads(conn, user).await?,
        notifications: account::notifications(conn, user).await?,
        push_subscriptions: account::push_subscriptions(conn, user).await?,
        veto_rooms: account::veto_rooms(conn, user).await?,
    })
}

/// Abre a leitura num instante só: as queries seguintes veem o banco como
/// estava na primeira.
pub async fn snapshot(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query!("set transaction isolation level repeatable read")
        .execute(conn)
        .await?;
    Ok(())
}
