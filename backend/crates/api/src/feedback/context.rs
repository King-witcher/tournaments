//! A página de onde o feedback veio, como o front a manda
//! (`location.pathname`): o caminho guardado (sem o idioma, sem query nem
//! fragmento e sem os tokens dos links de convite e da sala de veto: o da sala
//! dá a gestão dela, e o do convite deixa entrar na comunidade; são as duas
//! rotas do front com token no caminho) e os slugs candidatos a comunidade e
//! torneio (`/{comunidade}/{torneio}/...`),
//! que o banco confirma ou não. As rotas de fora das comunidades (`account`,
//! `veto`) não acham nada: os slugs delas são reservados.

use crate::shared::slug::is_well_formed;

/// Tamanho máximo do caminho guardado (o mesmo check está na tabela).
pub const MAX_PATH: usize = 500;

const LOCALES: [&str; 3] = ["pt", "es", "en"];

/// O que fica no lugar do token.
const TOKEN_MASK: &str = "[token]";

/// As rotas do front com token no caminho (`/veto/{token}`, `/invite/{token}`).
const TOKEN_ROUTES: [&str; 2] = ["veto", "invite"];

#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    /// Começa com `/`.
    pub path: String,
    pub tenant: Option<String>,
    pub tournament: Option<String>,
}

/// `None`: não é um caminho (não começa com `/` ou tem caractere de controle).
pub fn page(raw: &str) -> Option<Page> {
    if !raw.starts_with('/') || raw.chars().any(char::is_control) {
        return None;
    }
    let raw = raw.split(['?', '#']).next().unwrap_or_default();
    let mut segments: Vec<&str> = raw.split('/').filter(|s| !s.is_empty()).collect();
    if segments.first().is_some_and(|s| LOCALES.contains(s)) {
        segments.remove(0);
    }
    if segments.first().is_some_and(|s| TOKEN_ROUTES.contains(s)) && segments.len() > 1 {
        segments[1] = TOKEN_MASK;
    }
    let slug = |i: usize| {
        segments
            .get(i)
            .filter(|s| is_well_formed(s))
            .map(|s| (*s).to_owned())
    };
    let tenant = slug(0);
    let tournament = tenant.as_ref().and_then(|_| slug(1));
    let path: String = format!("/{}", segments.join("/"))
        .chars()
        .take(MAX_PATH)
        .collect();
    Some(Page {
        path,
        tenant,
        tournament,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_locale_and_the_query_go_away() {
        let p = page("/pt/quake-br/copa/bracket?stage=2#x").unwrap();
        assert_eq!(p.path, "/quake-br/copa/bracket");
        assert_eq!(p.tenant.as_deref(), Some("quake-br"));
        assert_eq!(p.tournament.as_deref(), Some("copa"));
        assert_eq!(page("/en").unwrap().path, "/");
        assert_eq!(page("/").unwrap().tenant, None);
    }

    #[test]
    fn tokens_are_not_kept() {
        let p = page("/es/veto/AbCdEf123").unwrap();
        assert_eq!(p.path, "/veto/[token]");
        assert_eq!(page("/veto").unwrap().path, "/veto");
        assert_eq!(page("/pt/invite/k7m2p9qx").unwrap().path, "/invite/[token]");
    }

    #[test]
    fn not_a_path() {
        assert_eq!(page("quake-br"), None);
        assert_eq!(page("/a\nb"), None);
        assert_eq!(page("/Quake/x").unwrap().tenant, None);
        assert!(page(&format!("/{}", "a".repeat(900))).unwrap().path.len() <= MAX_PATH);
    }
}
