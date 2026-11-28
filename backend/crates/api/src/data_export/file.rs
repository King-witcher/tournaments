//! O arquivo: o que o banco devolveu, com as imagens como link (as públicas
//! pelo CDN; as privadas assinadas, com a validade no topo), a frase que o
//! explica e o nome com que ele é baixado, no idioma da conta.

use chrono::{DateTime, Utc};

use super::{
    db::Collected,
    types::{
        DataExport, ExportAccount, ExportCommunity, ExportFeedback, ExportRating, ExportScreenshot,
        ExportSession, ExportSignIn, ExportTicketMessage,
    },
};
use crate::{
    auth::SessionInfo,
    shared::{Locale, Storage, public_url},
};

/// O que o arquivo é, para quem o abrir sem lembrar de onde veio.
pub fn about(locale: Locale) -> &'static str {
    match locale {
        Locale::Pt => {
            "Cópia de tudo o que o Telefrag guarda sobre você, gerada a seu pedido em Conta › Seus dados. As datas estão em UTC."
        }
        Locale::Es => {
            "Copia de todo lo que Telefrag guarda sobre ti, generada a tu pedido en Cuenta › Tus datos. Las fechas están en UTC."
        }
        Locale::En => {
            "A copy of everything Telefrag stores about you, generated at your request in Account › Your data. Dates are in UTC."
        }
    }
}

/// O nome do arquivo baixado: `telefrag-dados-2026-11-28.json`.
pub fn file_name(locale: Locale, at: DateTime<Utc>) -> String {
    let word = match locale {
        Locale::Pt => "dados",
        Locale::Es => "datos",
        Locale::En => "data",
    };
    format!("telefrag-{word}-{}.json", at.format("%Y-%m-%d"))
}

/// Monta o arquivo. Sem o bucket privado configurado, as imagens dele ficam
/// sem link.
pub fn assemble(
    data: Collected,
    sessions: Vec<SessionInfo>,
    storage: Option<&Storage>,
    locale: Locale,
    now: DateTime<Utc>,
) -> DataExport {
    let sign = |key: &str| storage.map(|s| s.get_url(key, now).to_string());
    let signs_any = storage.is_some()
        && (!data.screenshots.is_empty()
            || data
                .ticket_messages
                .iter()
                .any(|m| !m.image_keys.is_empty())
            || data.feedback.iter().any(|f| !f.image_keys.is_empty()));
    let account = data.account;
    DataExport {
        about: about(locale).to_owned(),
        generated_at: now,
        private_links_valid_until: signs_any.then(|| Storage::get_url_valid_until(now)),
        sign_in: ExportSignIn {
            password_set_at: account.password_set_at,
            providers: data.providers,
        },
        account: ExportAccount {
            display_name: account.display_name,
            locale: account.locale,
            email: account.email,
            created_at: account.created_at,
            terms_accepted_at: account.terms_accepted_at,
            photo_url: account.avatar_key.as_deref().and_then(public_url),
            discord_avatar_url: account.avatar_url,
            deletion_scheduled_for: account.deletion_due_at,
            site_admin: account.is_superadmin,
        },
        sessions: sessions
            .into_iter()
            .map(|s| ExportSession {
                browser: s.user_agent,
                created_at: s.created_at,
                expires_at: s.expires_at,
                current: s.current,
            })
            .collect(),
        account_activity: data.account_activity,
        other_actions: data.other_actions,
        communities: data
            .communities
            .into_iter()
            .map(|c| ExportCommunity {
                rating: c.rating.map(|rating| ExportRating {
                    rating,
                    games: c.games.unwrap_or(0),
                    wins: c.wins.unwrap_or(0),
                    losses: c.losses.unwrap_or(0),
                    last_game_at: c.last_game_at,
                }),
                name: c.name,
                url: c.url,
                role: c.role,
                nickname: c.nickname,
                joined_at: c.joined_at,
                left_at: c.left_at,
                removed: c.removed,
            })
            .collect(),
        rating_history: data.rating_history,
        tournaments: data.tournaments,
        matches: data.matches,
        games: data.games,
        match_history: data.match_history,
        veto_choices: data.veto_choices,
        screenshots: data
            .screenshots
            .into_iter()
            .map(|s| ExportScreenshot {
                url: sign(&s.object_key),
                community: s.community,
                tournament: s.tournament,
                stage: s.stage,
                match_key: s.match_key,
                game: s.game,
                uploaded_at: s.uploaded_at,
            })
            .collect(),
        tickets: data.tickets,
        ticket_messages: data
            .ticket_messages
            .into_iter()
            .map(|m| ExportTicketMessage {
                images: m.image_keys.iter().filter_map(|k| sign(k)).collect(),
                community: m.community,
                tournament: m.tournament,
                ticket: m.ticket,
                at: m.at,
                text: m.text,
            })
            .collect(),
        feedback: data
            .feedback
            .into_iter()
            .map(|f| ExportFeedback {
                images: f.image_keys.iter().filter_map(|k| sign(k)).collect(),
                at: f.at,
                title: f.title,
                message: f.message,
                page: f.page,
                locale: f.locale,
                browser: f.browser,
                window_width: f.window_width,
                window_height: f.window_height,
                theme: f.theme,
            })
            .collect(),
        uploads: data.uploads,
        notifications: data.notifications,
        push_subscriptions: data.push_subscriptions,
        veto_rooms: data.veto_rooms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_named_by_the_account_language_and_the_utc_day() {
        let at = "2026-11-28T23:30:00Z".parse().unwrap();
        assert_eq!(file_name(Locale::Pt, at), "telefrag-dados-2026-11-28.json");
        assert_eq!(file_name(Locale::Es, at), "telefrag-datos-2026-11-28.json");
        assert_eq!(file_name(Locale::En, at), "telefrag-data-2026-11-28.json");
    }
}
