//! Os nomes do que a resposta mostra.

use std::collections::HashMap;

use sqlx::{PgPool, types::Json};

use crate::{
    shared::{ApiError, Locale},
    statistics::tally::Named,
    tenants::TenantId,
    tournaments::{NameTranslation, TournamentLabel},
};

/// Os nomes de todos os mapas e de todos os campeões (tabelas pequenas, do site).
pub async fn names(db: &PgPool) -> Result<(HashMap<i64, Named>, HashMap<i64, Named>), sqlx::Error> {
    let maps = sqlx::query!("select id, slug, name from maps")
        .fetch_all(db)
        .await?;
    let champions = sqlx::query!("select id, slug, name from champions")
        .fetch_all(db)
        .await?;
    let named = |id, slug, name| (id, Named { slug, name });
    Ok((
        maps.into_iter()
            .map(|r| named(r.id, r.slug, r.name))
            .collect(),
        champions
            .into_iter()
            .map(|r| named(r.id, r.slug, r.name))
            .collect(),
    ))
}

/// O nome (com as traduções) dos torneios `ids` do tenant.
pub async fn tournament_labels(
    db: &PgPool,
    tenant: TenantId,
    ids: &[i64],
) -> Result<HashMap<i64, TournamentLabel>, ApiError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query!(
        r#"select t.id, t.slug, t.locale, t.name,
                  coalesce((select json_agg(json_build_object('locale', tr.locale, 'name', tr.name)
                                            order by tr.locale)
                            from tournament_translations tr
                            where tr.tournament_id = t.id), '[]'::json)
                      as "translations!: Json<Vec<NameTranslation>>"
           from tournaments t
           where t.tenant_id = $1 and t.id = any($2)"#,
        tenant.get(),
        ids
    )
    .fetch_all(db)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok((
                r.id,
                TournamentLabel {
                    slug: r.slug,
                    locale: Locale::from_db(&r.locale)?,
                    name: r.name,
                    translations: r.translations.0,
                },
            ))
        })
        .collect()
}
