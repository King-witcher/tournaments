//! As planilhas: CSV em UTF-8 com BOM (o Excel só lê os acentos com ele),
//! linhas em CRLF e o separador do idioma da conta. Toda célula de texto
//! passa por [`neutralize`]: o que um programa de planilhas leria como
//! fórmula ganha um apóstrofo na frente (apelido, comentário, mensagem, nome
//! de comunidade, navegador: tudo isso vem de usuário). Número do banco sai
//! como número (`-15` de uma variação de rating não é fórmula).

use std::borrow::Cow;

use chrono::{DateTime, Utc};

const BOM: &str = "\u{feff}";

/// O que um programa de planilhas lê como começo de fórmula, com as formas
/// de largura inteira, que o Excel também aceita.
const FORMULA_START: [char; 8] = ['=', '+', '-', '@', '＝', '＋', '－', '＠'];

/// Uma célula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// Texto, de usuário ou do catálogo: neutralizado.
    Text(String),
    /// Número do banco, escrito como está.
    Int(i64),
    Empty,
}

impl Cell {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// Texto opcional; nulo vira célula vazia.
    pub fn opt(value: Option<&str>) -> Self {
        value.map_or(Self::Empty, Self::text)
    }

    pub fn int(value: impl Into<i64>) -> Self {
        Self::Int(value.into())
    }

    pub fn opt_int<T: Into<i64>>(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Self::int)
    }

    /// Data e hora em UTC, num formato que os programas de planilhas leem
    /// como data em qualquer idioma (`2026-11-28 14:03:22`).
    pub fn date(at: DateTime<Utc>) -> Self {
        Self::Text(at.format("%Y-%m-%d %H:%M:%S").to_string())
    }

    pub fn opt_date(at: Option<DateTime<Utc>>) -> Self {
        at.map_or(Self::Empty, Self::date)
    }
}

/// Uma planilha em construção.
pub struct Sheet {
    separator: char,
    columns: usize,
    rows: usize,
    out: String,
}

impl Sheet {
    pub fn new(separator: char, headers: &[&str]) -> Self {
        let mut sheet = Self {
            separator,
            columns: headers.len(),
            rows: 0,
            out: String::from(BOM),
        };
        sheet.line(headers.iter().map(|h| Cell::text(*h)).collect());
        sheet
    }

    pub fn row(&mut self, cells: Vec<Cell>) {
        self.rows += 1;
        self.line(cells);
    }

    /// Quantas linhas, sem o cabeçalho.
    pub const fn rows(&self) -> usize {
        self.rows
    }

    pub fn finish(self) -> Vec<u8> {
        self.out.into_bytes()
    }

    fn line(&mut self, cells: Vec<Cell>) {
        debug_assert_eq!(cells.len(), self.columns, "colunas da planilha");
        for (i, cell) in cells.iter().enumerate() {
            if i > 0 {
                self.out.push(self.separator);
            }
            match cell {
                Cell::Text(text) => self.out.push_str(&quote(&neutralize(text))),
                Cell::Int(n) => self.out.push_str(&n.to_string()),
                Cell::Empty => {}
            }
        }
        self.out.push_str("\r\n");
    }
}

/// O texto como entra numa célula: sem caracteres de controle (a quebra de
/// linha fica; a tabulação vira espaço) e, se um programa de planilhas o
/// leria como fórmula, com um apóstrofo na frente. Conta como começo de
/// fórmula `=`, `+`, `-` e `@`, mesmo depois de espaços.
pub fn neutralize(text: &str) -> Cow<'_, str> {
    let clean: Cow<'_, str> = if text.chars().any(|c| is_dropped(c) || c == '\t') {
        Cow::Owned(
            text.chars()
                .filter(|c| !is_dropped(*c))
                .map(|c| if c == '\t' { ' ' } else { c })
                .collect(),
        )
    } else {
        Cow::Borrowed(text)
    };
    let start = clean.trim_start_matches(|c: char| c.is_whitespace() || is_invisible(c));
    if start.starts_with(FORMULA_START) {
        Cow::Owned(format!("'{clean}"))
    } else {
        clean
    }
}

/// O que não entra numa célula: os caracteres de controle, menos a quebra de
/// linha e a tabulação (que vira espaço), as quebras de linha do Unicode e as
/// marcas que invertem a direção da leitura.
fn is_dropped(c: char) -> bool {
    is_unprintable(c) && c != '\n' && c != '\t'
}

/// Caractere de controle, separador de linha ou de parágrafo do Unicode
/// (U+2028, U+2029) ou marca de direção (U+202A a U+202E, U+2066 a U+2069):
/// num texto puro, servem para forjar uma linha ou esconder o que está
/// escrito.
pub fn is_unprintable(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Caractere sem largura (espaço de largura zero, marcas de ordem e de
/// junção, BOM): na frente de um `=`, esconderia a fórmula da conferência.
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')
}

/// O campo entre aspas quando tem um separador (o de qualquer idioma), aspas,
/// quebra de linha ou espaço numa ponta; as aspas de dentro, dobradas
/// (RFC 4180).
fn quote(field: &str) -> Cow<'_, str> {
    let needs =
        field.contains([',', ';', '"', '\n']) || field.starts_with(' ') || field.ends_with(' ');
    if needs {
        Cow::Owned(format!("\"{}\"", field.replace('"', "\"\"")))
    } else {
        Cow::Borrowed(field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(bytes: Vec<u8>) -> String {
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn formulas_are_neutralized() {
        for raw in [
            "=HYPERLINK(\"http://exemplo.com\";\"clique\")",
            "=cmd|' /C calc'!A0",
            "+1+1",
            "-2+3",
            "@SUM(1,2)",
            "  =1+1",
            "\t=1+1",
            "\r=1+1",
            "\n=1+1",
            "＝1+1",
            "＋1",
            "－1",
            "＠x",
            "\u{0}=1+1",
            "\u{200b}=1+1",
            "\u{feff} \u{200e}=1+1",
            "\u{202e}=1+1",
            "\u{2028}=1+1",
        ] {
            let cell = neutralize(raw);
            assert!(cell.starts_with('\''), "{raw:?} virou {cell:?}");
        }
    }

    #[test]
    fn plain_text_stays_as_it_is() {
        for raw in [
            "Ana",
            "a=b",
            "1-2",
            "e-mail@exemplo.com",
            "",
            "linha 1\nlinha 2",
            "'já",
        ] {
            assert_eq!(neutralize(raw), raw);
        }
    }

    #[test]
    fn control_characters_leave() {
        assert_eq!(neutralize("a\u{0}b\u{7}c\rd\te\u{1b}[0m"), "abcd e[0m");
        assert_eq!(neutralize("linha 1\r\nlinha 2"), "linha 1\nlinha 2");
        assert_eq!(neutralize("a\u{2028}b\u{202e}c\u{2066}d"), "abcd");
    }

    #[test]
    fn the_sheet_has_bom_header_and_crlf() {
        let mut sheet = Sheet::new(';', &["Nome", "Rating"]);
        sheet.row(vec![Cell::text("Ana"), Cell::int(1500)]);
        sheet.row(vec![Cell::Empty, Cell::int(-15)]);
        assert_eq!(sheet.rows(), 2);
        let bytes = sheet.finish();
        assert_eq!(&bytes[..3], [0xEF, 0xBB, 0xBF]);
        assert_eq!(text(bytes), "\u{feff}Nome;Rating\r\nAna;1500\r\n;-15\r\n");
    }

    #[test]
    fn fields_are_quoted_when_they_must() {
        let mut sheet = Sheet::new(';', &["a", "b", "c", "d", "e"]);
        sheet.row(vec![
            Cell::text("um; dois"),
            Cell::text("disse \"oi\""),
            Cell::text("linha 1\nlinha 2"),
            Cell::text(" ponta "),
            Cell::text("um, dois"),
        ]);
        assert_eq!(
            text(sheet.finish()),
            "\u{feff}a;b;c;d;e\r\n\"um; dois\";\"disse \"\"oi\"\"\";\"linha 1\nlinha 2\";\" ponta \";\"um, dois\"\r\n"
        );
    }

    /// A fórmula que tenta fechar o campo e abrir outro continua num campo
    /// só, com o apóstrofo.
    #[test]
    fn a_formula_cannot_break_out_of_its_field() {
        let mut sheet = Sheet::new(',', &["apelido", "rating"]);
        sheet.row(vec![
            Cell::text("=1+1\",=HYPERLINK(\"http://x\")"),
            Cell::int(1),
        ]);
        assert_eq!(
            text(sheet.finish()),
            "\u{feff}apelido,rating\r\n\"'=1+1\"\",=HYPERLINK(\"\"http://x\"\")\",1\r\n"
        );
    }

    #[test]
    fn dates_are_utc_and_sortable() {
        let at = "2026-11-28T23:30:05Z".parse().unwrap();
        assert_eq!(Cell::date(at), Cell::text("2026-11-28 23:30:05"));
        assert_eq!(Cell::opt_date(None), Cell::Empty);
    }
}
