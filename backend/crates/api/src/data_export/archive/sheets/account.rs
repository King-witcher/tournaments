//! As planilhas da conta: sessões, atividade, outras ações, feedback,
//! arquivos enviados, notificações, push e salas de veto.

use super::{Doc, browser, build, date, details, images, images_left_out, left_out, paths, yes_no};
use crate::{
    data_export::{
        archive::{
            csv::Cell,
            lang::{self, t},
        },
        types::DataExport,
    },
    shared::Locale,
};

pub fn sessions(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "sessoes", "sesiones", "sessions"),
        t(
            l,
            "Sessões abertas.",
            "Sesiones abiertas.",
            "Open sessions.",
        ),
        &[
            browser(l),
            t(l, "Aberta em (UTC)", "Abierta el (UTC)", "Opened at (UTC)"),
            t(l, "Expira em (UTC)", "Vence el (UTC)", "Expires at (UTC)"),
            t(l, "Esta sessão", "Esta sesión", "This session"),
        ],
        &export.sessions,
        |s| {
            vec![
                Cell::opt(s.browser.as_deref()),
                Cell::date(s.created_at),
                Cell::date(s.expires_at),
                yes_no(l, s.current),
            ]
        },
    )
}

pub fn account_activity(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(
            l,
            "atividade-da-conta",
            "actividad-de-la-cuenta",
            "account-activity",
        ),
        t(
            l,
            "Entradas, senha, email e logins, com IP e navegador.",
            "Entradas, contraseña, email y accesos, con IP y navegador.",
            "Sign-ins, password, email, and logins, with IP address and browser.",
        ),
        &[
            date(l),
            t(l, "Ação", "Acción", "Action"),
            "IP",
            browser(l),
            t(l, "Detalhes", "Detalles", "Details"),
        ],
        &export.account_activity,
        |e| {
            vec![
                Cell::date(e.at),
                Cell::text(lang::account_action(l, &e.action)),
                Cell::opt(e.ip.as_deref()),
                Cell::opt(e.browser.as_deref()),
                details(&e.details),
            ]
        },
    )
}

pub fn other_actions(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "outras-acoes", "otras-acciones", "other-actions"),
        t(
            l,
            "O que você fez nas comunidades e ficou no registro delas. A ação aparece pelo código do registro.",
            "Lo que hiciste en las comunidades y quedó en el registro de ellas. La acción aparece por el código del registro.",
            "What you did in communities that went to their log. The action appears by its log code.",
        ),
        &[
            date(l),
            t(l, "Ação", "Acción", "Action"),
            super::community(l),
            super::tournament(l),
        ],
        &export.other_actions,
        |a| {
            vec![
                Cell::date(a.at),
                Cell::text(a.action.as_str()),
                Cell::opt(a.community.as_deref()),
                Cell::opt(a.tournament.as_deref()),
            ]
        },
    )
}

pub fn feedback(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "feedback", "comentarios", "feedback"),
        t(
            l,
            "Feedback que você enviou sobre o site.",
            "Comentarios que enviaste sobre el sitio.",
            "Feedback you sent about the site.",
        ),
        &[
            date(l),
            t(l, "Título", "Título", "Title"),
            t(l, "Mensagem", "Mensaje", "Message"),
            t(l, "Página", "Página", "Page"),
            t(l, "Idioma", "Idioma", "Language"),
            browser(l),
            t(
                l,
                "Largura da janela",
                "Ancho de la ventana",
                "Window width",
            ),
            t(l, "Altura da janela", "Alto de la ventana", "Window height"),
            t(l, "Tema", "Tema", "Theme"),
            images(l),
            images_left_out(l),
        ],
        &export.feedback,
        |f| {
            vec![
                Cell::date(f.at),
                Cell::text(f.title.as_str()),
                Cell::text(f.message.as_deref().unwrap_or("")),
                Cell::text(f.page.as_str()),
                Cell::text(lang::language(&f.locale)),
                Cell::text(f.browser.as_str()),
                Cell::opt_int(f.window_width),
                Cell::opt_int(f.window_height),
                Cell::text(lang::theme(l, &f.theme)),
                paths(&f.images),
                left_out(f.images_left_out),
            ]
        },
    )
}

pub fn uploads(export: &DataExport, l: Locale) -> Option<Doc> {
    let not_included = t(l, "Não incluído", "No incluido", "Not included");
    build(
        l,
        t(
            l,
            "arquivos-enviados",
            "archivos-enviados",
            "uploaded-files",
        ),
        t(
            l,
            "Cada arquivo que você enviou, com data, IP e navegador, e quando ele saiu do site.",
            "Cada archivo que enviaste, con fecha, IP y navegador, y cuándo salió del sitio.",
            "Each file you uploaded, with date, IP address, and browser, and when it left the site.",
        ),
        &[
            t(l, "Tipo", "Tipo", "Type"),
            t(
                l,
                "Enviado em (UTC)",
                "Enviado el (UTC)",
                "Uploaded at (UTC)",
            ),
            t(
                l,
                "Arquivo na cópia",
                "Archivo en la copia",
                "File in the copy",
            ),
            t(
                l,
                "Saiu do site em (UTC)",
                "Salió del sitio el (UTC)",
                "Left the site at (UTC)",
            ),
            t(l, "Tamanho (bytes)", "Tamaño (bytes)", "Size (bytes)"),
            t(l, "Formato", "Formato", "Format"),
            super::community(l),
            super::tournament(l),
            "IP",
            browser(l),
            t(
                l,
                "Nome no armazenamento",
                "Nombre en el almacenamiento",
                "Name in storage",
            ),
        ],
        &export.uploads,
        |u| {
            let file = match (&u.included_as, u.released_at) {
                (Some(path), _) => Cell::text(path.as_str()),
                (None, Some(_)) => Cell::Empty,
                (None, None) => Cell::text(not_included),
            };
            vec![
                Cell::text(lang::upload_kind(l, &u.kind)),
                Cell::date(u.at),
                file,
                Cell::opt_date(u.released_at),
                Cell::int(u.size),
                Cell::text(u.content_type.as_str()),
                Cell::opt(u.community.as_deref()),
                Cell::opt(u.tournament.as_deref()),
                Cell::opt(u.ip.as_deref()),
                Cell::opt(u.browser.as_deref()),
                Cell::text(u.file.as_str()),
            ]
        },
    )
}

pub fn notifications(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "notificacoes", "notificaciones", "notifications"),
        t(
            l,
            "Notificações dos últimos 30 dias. O aviso aparece pelo código dele.",
            "Notificaciones de los últimos 30 días. El aviso aparece por su código.",
            "Notifications from the last 30 days. The notice appears by its code.",
        ),
        &[
            date(l),
            t(l, "Lida em (UTC)", "Leída el (UTC)", "Read at (UTC)"),
            t(l, "Aviso", "Aviso", "Notice"),
            t(l, "Página", "Página", "Page"),
            t(l, "Detalhes", "Detalles", "Details"),
        ],
        &export.notifications,
        |n| {
            vec![
                Cell::date(n.at),
                Cell::opt_date(n.read_at),
                Cell::opt(n.notice["code"].as_str()),
                Cell::opt(n.notice["path"].as_str()),
                details(&n.notice["params"]),
            ]
        },
    )
}

pub fn push_subscriptions(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(
            l,
            "notificacoes-push",
            "notificaciones-push",
            "push-notifications",
        ),
        t(
            l,
            "Navegadores em que você ativou as notificações.",
            "Navegadores en que activaste las notificaciones.",
            "Browsers where you turned on notifications.",
        ),
        &[
            t(
                l,
                "Endereço gerado pelo navegador",
                "Dirección generada por el navegador",
                "Address generated by the browser",
            ),
            t(l, "Idioma", "Idioma", "Language"),
            t(
                l,
                "Ativada em (UTC)",
                "Activada el (UTC)",
                "Turned on at (UTC)",
            ),
            t(l, "Último uso (UTC)", "Último uso (UTC)", "Last used (UTC)"),
        ],
        &export.push_subscriptions,
        |p| {
            vec![
                Cell::text(p.endpoint.as_str()),
                Cell::text(lang::language(&p.locale)),
                Cell::date(p.created_at),
                Cell::opt_date(p.last_used_at),
            ]
        },
    )
}

pub fn veto_rooms(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "salas-de-veto", "salas-de-veto", "veto-rooms"),
        t(
            l,
            "Salas de veto que você criou.",
            "Salas de veto que creaste.",
            "Veto rooms you created.",
        ),
        &[
            t(l, "Criada em (UTC)", "Creada el (UTC)", "Created at (UTC)"),
            t(l, "Expira em (UTC)", "Vence el (UTC)", "Expires at (UTC)"),
            t(
                l,
                "Jogadores por time",
                "Jugadores por equipo",
                "Players per team",
            ),
            t(l, "Melhor de", "Mejor de", "Best of"),
        ],
        &export.veto_rooms,
        |r| {
            vec![
                Cell::date(r.created_at),
                Cell::date(r.expires_at),
                Cell::int(r.team_size),
                Cell::int(r.best_of),
            ]
        },
    )
}
