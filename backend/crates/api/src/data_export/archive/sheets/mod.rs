//! As planilhas do ZIP: uma por assunto que é lista, montadas dos mesmos
//! dados do `dados.json` (`DataExport`), com o nome do arquivo, o título e os
//! cabeçalhos no idioma da conta. Assunto sem nenhum registro não vira
//! planilha. `account` tem as da conta e `play`, as das comunidades.

mod account;
mod play;

use serde_json::Value;

use super::{
    csv::{Cell, Sheet},
    lang::{self, t},
};
use crate::{data_export::types::DataExport, shared::Locale};

/// Uma planilha pronta.
pub struct Doc {
    /// O caminho dentro do ZIP.
    pub entry: String,
    /// O que ela traz, para o LEIA-ME.
    pub title: &'static str,
    /// Quantas linhas, sem o cabeçalho.
    pub rows: usize,
    pub bytes: Vec<u8>,
}

/// Todas as planilhas que têm o que mostrar, na ordem do LEIA-ME.
pub fn all(export: &DataExport, l: Locale) -> Vec<Doc> {
    [
        account::sessions(export, l),
        account::account_activity(export, l),
        account::other_actions(export, l),
        play::communities(export, l),
        play::rating_history(export, l),
        play::tournaments(export, l),
        play::matches(export, l),
        play::games(export, l),
        play::match_history(export, l),
        play::veto_choices(export, l),
        play::screenshots(export, l),
        play::tickets(export, l),
        play::ticket_messages(export, l),
        account::feedback(export, l),
        account::uploads(export, l),
        account::notifications(export, l),
        account::push_subscriptions(export, l),
        account::veto_rooms(export, l),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Monta a planilha `file` (o nome sem a pasta nem `.csv`) com uma linha por
/// item; sem itens, nenhuma.
fn build<T>(
    l: Locale,
    file: &'static str,
    title: &'static str,
    headers: &[&str],
    items: &[T],
    row: impl Fn(&T) -> Vec<Cell>,
) -> Option<Doc> {
    if items.is_empty() {
        return None;
    }
    let mut sheet = Sheet::new(lang::separator(l), headers);
    for item in items {
        sheet.row(row(item));
    }
    Some(Doc {
        entry: format!("{}/{file}.csv", lang::sheets_dir(l)),
        title,
        rows: sheet.rows(),
        bytes: sheet.finish(),
    })
}

// Os cabeçalhos que se repetem.

const fn community(l: Locale) -> &'static str {
    t(l, "Comunidade", "Comunidad", "Community")
}

const fn tournament(l: Locale) -> &'static str {
    t(l, "Torneio", "Torneo", "Tournament")
}

const fn stage(l: Locale) -> &'static str {
    t(l, "Fase", "Fase", "Stage")
}

/// A série, pelo código dela na chave (`wb-1-1`).
const fn series(l: Locale) -> &'static str {
    t(l, "Série", "Serie", "Match")
}

const fn game(l: Locale) -> &'static str {
    t(l, "Partida", "Partida", "Game")
}

const fn date(l: Locale) -> &'static str {
    t(l, "Data (UTC)", "Fecha (UTC)", "Date (UTC)")
}

const fn browser(l: Locale) -> &'static str {
    t(l, "Navegador", "Navegador", "Browser")
}

const fn status(l: Locale) -> &'static str {
    t(l, "Situação", "Estado", "Status")
}

const fn images(l: Locale) -> &'static str {
    t(
        l,
        "Imagens na cópia",
        "Imágenes en la copia",
        "Images in the copy",
    )
}

const fn images_left_out(l: Locale) -> &'static str {
    t(
        l,
        "Imagens não incluídas",
        "Imágenes no incluidas",
        "Images not included",
    )
}

fn yes_no(l: Locale, value: bool) -> Cell {
    Cell::text(lang::yes_no(l, value))
}

/// Os caminhos das imagens de uma mensagem, um por linha da célula.
fn paths(files: &[String]) -> Cell {
    if files.is_empty() {
        Cell::Empty
    } else {
        Cell::text(files.join("\n"))
    }
}

/// Quantas ficaram fora; zero é célula vazia.
fn left_out(count: usize) -> Cell {
    match i64::try_from(count) {
        Ok(n) if n > 0 => Cell::Int(n),
        _ => Cell::Empty,
    }
}

/// Um objeto JSON pequeno (o complemento de uma ação, os parâmetros de um
/// aviso) como `chave: valor`, um por linha da célula.
fn details(value: &Value) -> Cell {
    let Some(map) = value.as_object() else {
        return if value.is_null() {
            Cell::Empty
        } else {
            Cell::text(value.to_string())
        };
    };
    if map.is_empty() {
        return Cell::Empty;
    }
    let lines: Vec<String> = map
        .iter()
        .map(|(key, value)| match value {
            Value::String(text) => format!("{key}: {text}"),
            other => format!("{key}: {other}"),
        })
        .collect();
    Cell::text(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn details_read_as_lines() {
        assert_eq!(
            details(&json!({ "method": "password", "all": true })),
            Cell::text("all: true\nmethod: password")
        );
        assert_eq!(details(&json!({})), Cell::Empty);
        assert_eq!(details(&Value::Null), Cell::Empty);
        assert_eq!(details(&json!([1, 2])), Cell::text("[1,2]"));
    }

    #[test]
    fn an_empty_subject_has_no_sheet() {
        let none: [i32; 0] = [];
        assert!(build(Locale::Pt, "x", "X", &["a"], &none, |_| vec![]).is_none());
        let doc = build(Locale::Pt, "x", "X", &["a"], &[1], |n| vec![Cell::int(*n)]).unwrap();
        assert_eq!((doc.entry.as_str(), doc.rows), ("planilhas/x.csv", 1));
        let doc = build(Locale::En, "x", "X", &["a", "b"], &[1], |n| {
            vec![Cell::int(*n), Cell::Empty]
        })
        .unwrap();
        assert_eq!(doc.entry, "spreadsheets/x.csv");
        assert_eq!(doc.bytes, "\u{feff}a,b\r\n1,\r\n".as_bytes());
    }
}
