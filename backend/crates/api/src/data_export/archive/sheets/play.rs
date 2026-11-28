//! As planilhas das comunidades: participação e rating, torneios, séries,
//! partidas, veto, capturas de tela e chamados.

use super::{
    Doc, build, community, date, game, images, images_left_out, left_out, paths, series, stage,
    status, tournament, yes_no,
};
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

/// O resultado de quem pede; nulo (pendente ou empate) é célula vazia.
fn outcome(l: Locale, won: Option<bool>) -> Cell {
    won.map_or(Cell::Empty, |won| Cell::text(lang::outcome(l, won)))
}

pub fn communities(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "comunidades", "comunidades", "communities"),
        t(
            l,
            "Comunidades de que você participa ou participou, com o apelido e o rating.",
            "Comunidades en las que participas o participaste, con el apodo y el rating.",
            "Communities you are or were a member of, with your nickname and rating.",
        ),
        &[
            community(l),
            t(l, "Endereço", "Dirección", "Address"),
            t(l, "Papel", "Rol", "Role"),
            t(l, "Apelido", "Apodo", "Nickname"),
            t(l, "Entrou em (UTC)", "Entró el (UTC)", "Joined at (UTC)"),
            t(l, "Saiu em (UTC)", "Salió el (UTC)", "Left at (UTC)"),
            t(
                l,
                "Removido pela organização",
                "Quitado por la organización",
                "Removed by the organizers",
            ),
            "Rating",
            t(l, "Partidas", "Partidas", "Games"),
            t(l, "Vitórias", "Victorias", "Wins"),
            t(l, "Derrotas", "Derrotas", "Losses"),
            t(
                l,
                "Última partida (UTC)",
                "Última partida (UTC)",
                "Last game (UTC)",
            ),
        ],
        &export.communities,
        |c| {
            let rating = c.rating.as_ref();
            vec![
                Cell::text(c.name.as_str()),
                Cell::text(c.url.as_str()),
                Cell::text(lang::role(l, &c.role)),
                Cell::text(c.nickname.as_str()),
                Cell::date(c.joined_at),
                Cell::opt_date(c.left_at),
                yes_no(l, c.removed),
                Cell::opt_int(rating.map(|r| r.rating)),
                Cell::opt_int(rating.map(|r| r.games)),
                Cell::opt_int(rating.map(|r| r.wins)),
                Cell::opt_int(rating.map(|r| r.losses)),
                Cell::opt_date(rating.and_then(|r| r.last_game_at)),
            ]
        },
    )
}

pub fn rating_history(export: &DataExport, l: Locale) -> Option<Doc> {
    let adjustment = t(
        l,
        "Ajuste da organização",
        "Ajuste de la organización",
        "Adjustment by the organizers",
    );
    build(
        l,
        t(
            l,
            "historico-de-rating",
            "historial-de-rating",
            "rating-history",
        ),
        t(
            l,
            "Cada mudança do seu rating.",
            "Cada cambio de tu rating.",
            "Each change to your rating.",
        ),
        &[
            community(l),
            date(l),
            t(l, "Variação", "Variación", "Change"),
            t(l, "Rating depois", "Rating después", "Rating after"),
            t(l, "Motivo", "Motivo", "Reason"),
            t(
                l,
                "Justificativa do ajuste",
                "Justificación del ajuste",
                "Adjustment note",
            ),
        ],
        &export.rating_history,
        |h| {
            vec![
                Cell::text(h.community.as_str()),
                Cell::date(h.at),
                Cell::int(h.delta),
                Cell::int(h.rating_after),
                Cell::text(h.won.map_or(adjustment, |won| lang::outcome(l, won))),
                Cell::opt(h.adjustment_reason.as_deref()),
            ]
        },
    )
}

pub fn tournaments(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "torneios", "torneos", "tournaments"),
        t(
            l,
            "Torneios em que você se inscreveu.",
            "Torneos en los que te inscribiste.",
            "Tournaments you registered for.",
        ),
        &[
            community(l),
            tournament(l),
            t(l, "Endereço", "Dirección", "Address"),
            status(l),
            t(
                l,
                "Inscrição em (UTC)",
                "Inscripción el (UTC)",
                "Registered at (UTC)",
            ),
            t(
                l,
                "Check-in em (UTC)",
                "Check-in el (UTC)",
                "Check-in at (UTC)",
            ),
            t(l, "Time", "Equipo", "Team"),
            t(l, "Capitão", "Capitán", "Captain"),
            t(
                l,
                "Desistência do time em (UTC)",
                "Abandono del equipo el (UTC)",
                "Team withdrew at (UTC)",
            ),
        ],
        &export.tournaments,
        |p| {
            vec![
                Cell::text(p.community.as_str()),
                Cell::text(p.tournament.as_str()),
                Cell::text(p.url.as_str()),
                Cell::text(lang::tournament_status(l, &p.status)),
                Cell::date(p.registered_at),
                Cell::opt_date(p.checked_in_at),
                Cell::opt(p.team.as_deref()),
                yes_no(l, p.captain),
                Cell::opt_date(p.withdrawn_at),
            ]
        },
    )
}

pub fn matches(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "series", "series", "matches"),
        t(
            l,
            "Séries do seu time em cada torneio.",
            "Series de tu equipo en cada torneo.",
            "Your team’s matches in each tournament.",
        ),
        &[
            community(l),
            tournament(l),
            stage(l),
            series(l),
            t(l, "Melhor de", "Mejor de", "Best of"),
            t(l, "Adversário", "Rival", "Opponent"),
            status(l),
            t(
                l,
                "Partidas que você venceu",
                "Partidas que ganaste",
                "Games you won",
            ),
            t(
                l,
                "Partidas do adversário",
                "Partidas del rival",
                "Games the opponent won",
            ),
            t(l, "Resultado", "Resultado", "Result"),
        ],
        &export.matches,
        |m| {
            vec![
                Cell::text(m.community.as_str()),
                Cell::text(m.tournament.as_str()),
                Cell::int(m.stage),
                Cell::text(m.match_key.as_str()),
                Cell::int(m.best_of),
                Cell::opt(m.opponent.as_deref()),
                Cell::text(lang::result_status(l, &m.status)),
                Cell::opt_int(m.your_maps),
                Cell::opt_int(m.opponent_maps),
                outcome(l, m.won),
            ]
        },
    )
}

pub fn games(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "partidas", "partidas", "games"),
        t(
            l,
            "Partidas que você jogou.",
            "Partidas que jugaste.",
            "Games you played.",
        ),
        &[
            community(l),
            tournament(l),
            stage(l),
            series(l),
            game(l),
            t(l, "Mapa", "Mapa", "Map"),
            status(l),
            t(l, "Seus frags", "Tus frags", "Your frags"),
            t(
                l,
                "Frags do adversário",
                "Frags del rival",
                "Opponent’s frags",
            ),
            t(l, "Resultado", "Resultado", "Result"),
            t(
                l,
                "Enviada em (UTC)",
                "Enviada el (UTC)",
                "Reported at (UTC)",
            ),
            t(l, "Enviada por você", "Enviada por ti", "Reported by you"),
            t(
                l,
                "Contestada por você",
                "Impugnada por ti",
                "Disputed by you",
            ),
            t(
                l,
                "Comentário da sua contestação",
                "Comentario de tu impugnación",
                "Your dispute comment",
            ),
        ],
        &export.games,
        |g| {
            vec![
                Cell::text(g.community.as_str()),
                Cell::text(g.tournament.as_str()),
                Cell::int(g.stage),
                Cell::text(g.match_key.as_str()),
                Cell::int(g.number),
                Cell::opt(g.map.as_deref()),
                Cell::text(lang::result_status(l, &g.status)),
                Cell::opt_int(g.your_frags),
                Cell::opt_int(g.opponent_frags),
                outcome(l, Some(g.won)),
                Cell::date(g.reported_at),
                yes_no(l, g.reported_by_you),
                yes_no(l, g.contested_by_you),
                Cell::opt(g.contest_comment.as_deref()),
            ]
        },
    )
}

pub fn match_history(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(
            l,
            "historico-das-series",
            "historial-de-las-series",
            "match-history",
        ),
        t(
            l,
            "O que você fez nas séries, com o comentário que escreveu.",
            "Lo que hiciste en las series, con el comentario que escribiste.",
            "What you did in matches, with the comment you wrote.",
        ),
        &[
            community(l),
            tournament(l),
            stage(l),
            series(l),
            game(l),
            t(l, "Ação", "Acción", "Action"),
            t(l, "Comentário", "Comentario", "Comment"),
            date(l),
        ],
        &export.match_history,
        |e| {
            vec![
                Cell::text(e.community.as_str()),
                Cell::text(e.tournament.as_str()),
                Cell::int(e.stage),
                Cell::text(e.match_key.as_str()),
                Cell::opt_int(e.game),
                Cell::text(lang::match_event(l, &e.kind)),
                Cell::opt(e.comment.as_deref()),
                Cell::date(e.at),
            ]
        },
    )
}

pub fn veto_choices(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        "veto",
        t(
            l,
            "O que você fez no veto e os campeões escolhidos para você.",
            "Lo que hiciste en el veto y los campeones elegidos para ti.",
            "What you did in the veto and the champions picked for you.",
        ),
        &[
            community(l),
            tournament(l),
            stage(l),
            series(l),
            game(l),
            t(l, "Passo", "Paso", "Step"),
            t(l, "Mapa", "Mapa", "Map"),
            t(l, "Campeão", "Campeón", "Champion"),
            date(l),
        ],
        &export.veto_choices,
        |v| {
            vec![
                Cell::text(v.community.as_str()),
                Cell::text(v.tournament.as_str()),
                Cell::int(v.stage),
                Cell::text(v.match_key.as_str()),
                Cell::opt_int(v.game),
                Cell::text(lang::veto_step(l, &v.kind)),
                Cell::opt(v.map.as_deref()),
                Cell::opt(v.champion.as_deref()),
                Cell::date(v.at),
            ]
        },
    )
}

pub fn screenshots(export: &DataExport, l: Locale) -> Option<Doc> {
    let not_included = t(l, "Não incluída", "No incluida", "Not included");
    build(
        l,
        t(l, "capturas-de-tela", "capturas-de-pantalla", "screenshots"),
        t(
            l,
            "Capturas de tela que você enviou, com o nome de cada arquivo na pasta de imagens.",
            "Capturas de pantalla que enviaste, con el nombre de cada archivo en la carpeta de imágenes.",
            "Screenshots you uploaded, with the name of each file in the images folder.",
        ),
        &[
            community(l),
            tournament(l),
            stage(l),
            series(l),
            game(l),
            t(
                l,
                "Enviada em (UTC)",
                "Enviada el (UTC)",
                "Uploaded at (UTC)",
            ),
            t(
                l,
                "Arquivo na cópia",
                "Archivo en la copia",
                "File in the copy",
            ),
        ],
        &export.screenshots,
        |s| {
            vec![
                Cell::text(s.community.as_str()),
                Cell::text(s.tournament.as_str()),
                Cell::int(s.stage),
                Cell::text(s.match_key.as_str()),
                Cell::int(s.game),
                Cell::date(s.uploaded_at),
                Cell::text(s.file.as_deref().unwrap_or(not_included)),
            ]
        },
    )
}

pub fn tickets(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(l, "chamados", "solicitudes", "tickets"),
        t(
            l,
            "Chamados que você abriu.",
            "Solicitudes que abriste.",
            "Tickets you opened.",
        ),
        &[
            community(l),
            tournament(l),
            t(l, "Número", "Número", "Number"),
            t(l, "Título", "Título", "Title"),
            status(l),
            t(l, "Aberto em (UTC)", "Abierta el (UTC)", "Opened at (UTC)"),
            t(l, "Fechado em (UTC)", "Cerrada el (UTC)", "Closed at (UTC)"),
        ],
        &export.tickets,
        |k| {
            vec![
                Cell::text(k.community.as_str()),
                Cell::text(k.tournament.as_str()),
                Cell::int(k.number),
                Cell::text(k.title.as_str()),
                Cell::text(lang::ticket_status(l, &k.status)),
                Cell::date(k.opened_at),
                Cell::opt_date(k.closed_at),
            ]
        },
    )
}

pub fn ticket_messages(export: &DataExport, l: Locale) -> Option<Doc> {
    build(
        l,
        t(
            l,
            "mensagens-de-chamados",
            "mensajes-de-solicitudes",
            "ticket-messages",
        ),
        t(
            l,
            "Mensagens que você escreveu em chamados.",
            "Mensajes que escribiste en solicitudes.",
            "Messages you wrote in tickets.",
        ),
        &[
            community(l),
            tournament(l),
            t(l, "Chamado", "Solicitud", "Ticket"),
            date(l),
            t(l, "Mensagem", "Mensaje", "Message"),
            images(l),
            images_left_out(l),
        ],
        &export.ticket_messages,
        |m| {
            vec![
                Cell::text(m.community.as_str()),
                Cell::text(m.tournament.as_str()),
                Cell::int(m.ticket),
                Cell::date(m.at),
                Cell::text(m.text.as_str()),
                paths(&m.images),
                left_out(m.images_left_out),
            ]
        },
    )
}
