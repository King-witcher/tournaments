//! Os dados da cópia (`DataExport`): o que o banco devolveu, com cada imagem
//! pelo caminho que ela tem dentro do ZIP (nulo se não entrou) e a frase que
//! explica o arquivo, no idioma da conta. Sem links assinados: as imagens vão
//! no próprio ZIP, e um link que dá acesso ao bucket não tem por que ficar
//! num arquivo que a pessoa guarda ou repassa.

use chrono::{DateTime, Utc};

use super::{
    archive::Included,
    db::Collected,
    types::{
        DataExport, ExportAccount, ExportCommunity, ExportFeedback, ExportRating, ExportScreenshot,
        ExportSession, ExportSignIn, ExportTicketMessage, ExportUpload,
    },
};
use crate::{
    auth::SessionInfo,
    shared::{Locale, public_url},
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

/// Monta os dados, com as imagens que `images` diz que entraram no ZIP.
pub fn assemble(
    data: Collected,
    sessions: Vec<SessionInfo>,
    locale: Locale,
    now: DateTime<Utc>,
    images: &Included,
) -> DataExport {
    let account = data.account;
    DataExport {
        about: about(locale).to_owned(),
        generated_at: now,
        images_left_out: images.left_out,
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
            photo_file: account
                .avatar_key
                .as_deref()
                .and_then(|key| images.entry(key)),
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
                file: images.entry(&s.object_key),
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
            .map(|m| {
                let (files, left_out) = images.entries(&m.image_keys);
                ExportTicketMessage {
                    images: files,
                    images_left_out: left_out,
                    community: m.community,
                    tournament: m.tournament,
                    ticket: m.ticket,
                    at: m.at,
                    text: m.text,
                }
            })
            .collect(),
        feedback: data
            .feedback
            .into_iter()
            .map(|f| {
                let (files, left_out) = images.entries(&f.image_keys);
                ExportFeedback {
                    images: files,
                    images_left_out: left_out,
                    at: f.at,
                    title: f.title,
                    message: f.message,
                    page: f.page,
                    locale: f.locale,
                    browser: f.browser,
                    window_width: f.window_width,
                    window_height: f.window_height,
                    theme: f.theme,
                }
            })
            .collect(),
        uploads: data
            .uploads
            .into_iter()
            .map(|u| ExportUpload {
                included_as: images.entry(&u.object_key),
                kind: u.kind,
                file: u.object_key,
                size: u.size,
                content_type: u.content_type,
                community: u.community,
                tournament: u.tournament,
                ip: u.ip,
                browser: u.browser,
                at: u.at,
                released_at: u.released_at,
            })
            .collect(),
        notifications: data.notifications,
        push_subscriptions: data.push_subscriptions,
        veto_rooms: data.veto_rooms,
    }
}
