use crate::shared::{
    ApiError,
    slug::{SCANNER_PATHS, is_well_formed},
};

/// Slugs que colidem com rotas do front em `/{tenant}/...` (hoje `new`,
/// `about`, `ranking`, `members` e `settings`) ou que ficam guardados para
/// rotas futuras do tenant. Os de `SCANNER_PATHS` também.
const RESERVED_SLUGS: &[&str] = &[
    "about",
    "admin",
    "ajustes",
    "configuracoes",
    "edit",
    "members",
    "membros",
    "miembros",
    "new",
    "novo",
    "nuevo",
    "ranking",
    "rankings",
    "rating",
    "settings",
    "stats",
    "torneios",
    "torneos",
    "tournaments",
];

/// Na criação e na troca de endereço do rascunho.
pub fn validate_slug(slug: &str) -> Result<(), ApiError> {
    if !is_well_formed(slug) {
        return Err(ApiError::invalid("tournament.slug_invalid"));
    }
    if RESERVED_SLUGS.contains(&slug) || SCANNER_PATHS.contains(&slug) {
        return Err(ApiError::invalid("tournament.slug_reserved"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_codes() {
        assert!(validate_slug("copa-de-outubro").is_ok());
        assert_eq!(
            validate_slug("copa_outubro").unwrap_err().code,
            "tournament.slug_invalid"
        );
        for reserved in ["new", "jenkins"] {
            assert_eq!(
                validate_slug(reserved).unwrap_err().code,
                "tournament.slug_reserved"
            );
        }
    }
}
