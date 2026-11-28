//! Os nomes das entradas do ZIP. Todo caminho é montado pelo servidor, de
//! palavras do catálogo, números e pedaços reduzidos por [`slug`]; nenhum
//! texto de usuário entra como veio. [`is_safe`] é a conferência final, feita
//! em toda entrada antes de ela ser escrita: quem extrai o arquivo não pode
//! ser levado a gravar fora da pasta de destino (`..`, caminho absoluto, `\`,
//! letra de unidade) nem a tropeçar num nome que o sistema dele recusa.

/// Tamanho máximo do caminho de uma entrada.
pub const MAX_ENTRY_LEN: usize = 150;
/// Pastas, no máximo, até o arquivo.
const MAX_DEPTH: usize = 3;

/// Nomes que o Windows reserva, com qualquer extensão.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Reduz `text` a letras minúsculas sem acento, dígitos e hífen (um só por
/// vez, nunca nas pontas), com até `max` caracteres. O que sobra vazio vira
/// `x`.
pub fn slug(text: &str, max: usize) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if out.len() >= max {
            break;
        }
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "x".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// O caminho serve como entrada: até [`MAX_ENTRY_LEN`] caracteres, pastas
/// separadas por `/`, e cada parte só com letras ASCII, dígitos, `.`, `_` e
/// `-`, começando por letra ou dígito, sem `..`, sem ponto no fim e sem ser
/// um nome reservado do Windows.
pub fn is_safe(path: &str) -> bool {
    if path.is_empty() || path.len() > MAX_ENTRY_LEN {
        return false;
    }
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() <= MAX_DEPTH + 1 && parts.iter().all(|part| part_is_safe(part))
}

fn part_is_safe(part: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    let stem = part.split('.').next().unwrap_or("");
    part.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric())
        && part.chars().all(allowed)
        && !part.contains("..")
        && !part.ends_with('.')
        && !RESERVED.iter().any(|r| stem.eq_ignore_ascii_case(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_keeps_only_what_every_system_accepts() {
        assert_eq!(slug("quake-br", 30), "quake-br");
        assert_eq!(slug("Copa de Outubro!", 30), "copa-de-outubro");
        assert_eq!(slug("../../etc/passwd", 30), "etc-passwd");
        assert_eq!(slug("C:\\Windows\\system32", 30), "c-windows-system32");
        assert_eq!(slug("a\u{0}b\r\nc\td", 30), "a-b-c-d");
        assert_eq!(slug("São João", 30), "s-o-jo-o");
        assert_eq!(slug("   ", 30), "x");
        assert_eq!(slug("", 30), "x");
        assert_eq!(slug("..", 30), "x");
    }

    #[test]
    fn slug_respects_the_length_without_a_trailing_hyphen() {
        assert_eq!(slug("abcdefghij", 4), "abcd");
        assert_eq!(slug("abc-defghij", 4), "abc");
        assert_eq!(slug("a".repeat(500).as_str(), 30).len(), 30);
    }

    #[test]
    fn safe_paths() {
        for path in [
            "LEIA-ME.txt",
            "planilhas/sessoes.csv",
            "imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-1.webp",
            "images/profile-photo/profile-photo.jpg",
        ] {
            assert!(is_safe(path), "{path}");
        }
    }

    #[test]
    fn unsafe_paths() {
        let long = format!("{}.txt", "a".repeat(MAX_ENTRY_LEN));
        for path in [
            "",
            "/etc/passwd",
            "../fora.txt",
            "pasta/../fora.txt",
            "pasta/..",
            "pasta//arquivo.txt",
            "pasta/",
            "pasta\\arquivo.txt",
            "C:/arquivo.txt",
            "C:arquivo.txt",
            ".oculto",
            "-opcao.txt",
            "arquivo.",
            "a..b.txt",
            "com espaço.txt",
            "acentuação.txt",
            "quebra\nde-linha.txt",
            "nulo\0.txt",
            "NUL.txt",
            "pasta/con",
            "pasta/Lpt1.csv",
            "a/b/c/d/e.txt",
            long.as_str(),
        ] {
            assert!(!is_safe(path), "{path:?}");
        }
    }

    #[test]
    fn a_slug_is_always_a_safe_part() {
        for text in [
            "../..",
            "CON",
            "nul",
            "\\\\servidor\\pasta",
            "a:b",
            "ç",
            "-",
        ] {
            let name = format!("0001-{}.webp", slug(text, 30));
            assert!(is_safe(&name), "{name}");
        }
    }
}
