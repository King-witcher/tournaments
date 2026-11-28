//! Handlers das traduções de um torneio: uma por idioma diferente do original.

use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

use super::{
    changes,
    db::{self, StoredTournament},
    rules_images,
    texts::Texts,
    types::{PutTranslation, TournamentTranslation, TranslationPath},
};
use crate::{
    AppState,
    audit::{self, Action, Changes},
    shared::{ApiError, ErrorBody, JsonBody, Locale, PathParams},
    tenants::{Organizer, TenantMember},
};

#[utoipa::path(
    put,
    path = "/tenants/{slug}/tournaments/{tournament}/translations/{locale}",
    tag = "tournaments",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("locale" = crate::shared::Locale, Path, description = "Idioma da tradução"),
    ),
    request_body = PutTranslation,
    responses(
        (status = OK, body = TournamentTranslation, description = "Tradução criada ou substituída; encerrado o torneio, só o nome e a descrição mudam"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path (idioma desconhecido)"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found"),
        (status = CONFLICT, body = ErrorBody, description = "tournament.finished (regras diferentes das gravadas, com o torneio encerrado)"),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody, description = "tournament.translation_same_locale, tournament.name_invalid, tournament.description_invalid {max}, tournament.rules_invalid {max}, tournament.rules_image_invalid (imagem que não é uma enviada pela comunidade, ou `<img` em HTML), tournament.rules_images_too_many {max} (imagens distintas no torneio, somando o original e as traduções), request.invalid_body"),
    )
)]
pub async fn put_translation(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TranslationPath>,
    JsonBody(body): JsonBody<PutTranslation>,
) -> Result<Json<TournamentTranslation>, ApiError> {
    let mut tx = state.db.begin().await?;
    let found = db::find(&mut tx, member.tenant, &path.tournament, None)
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    if path.locale == found.locale {
        return Err(ApiError::invalid("tournament.translation_same_locale"));
    }
    let texts = Texts::clean(&body.name, &body.description, &body.rules)?;
    let saved = found.translations.iter().find(|t| t.locale == path.locale);
    let saved_rules = saved.map_or("", |t| t.rules.as_str());
    if found.status.is_finished() && texts.rules != saved_rules {
        return Err(ApiError::conflict("tournament.finished"));
    }
    db::put_translation(&mut tx, found.id, path.locale, &texts).await?;
    if texts.rules != saved_rules {
        let cdn = rules_images::cdn(&state);
        let locale = Some(path.locale);
        rules_images::save(&mut tx, member.tenant, found.id, locale, &texts.rules, cdn).await?;
    }
    let before = saved.map_or_else(
        || json!({}),
        |t| texts_json(&t.name, &t.description, &t.rules),
    );
    let after = texts_json(&texts.name, &texts.description, &texts.rules);
    let diff = Changes::between(&before, &after);
    if !diff.is_empty() {
        let entry = translation_entry(&found, member.user.id, path.locale, false);
        audit::record(&mut tx, entry.changes(diff)).await?;
    }
    changes::changed(&mut tx, found.id).await?;
    tx.commit().await?;
    Ok(Json(TournamentTranslation {
        locale: path.locale,
        name: texts.name,
        description: texts.description,
        rules: texts.rules,
    }))
}

#[utoipa::path(
    delete,
    path = "/tenants/{slug}/tournaments/{tournament}/translations/{locale}",
    tag = "tournaments",
    params(
        ("slug" = String, Path, description = "Slug do tenant"),
        ("tournament" = String, Path, description = "Slug do torneio"),
        ("locale" = crate::shared::Locale, Path, description = "Idioma da tradução"),
    ),
    responses(
        (status = NO_CONTENT, description = "Tradução removida; o idioma volta a mostrar o original, e as imagens das regras que só ela usava saem do bucket. Vale também com o torneio encerrado"),
        (status = BAD_REQUEST, body = ErrorBody, description = "request.invalid_path"),
        (status = UNAUTHORIZED, body = ErrorBody, description = "auth.unauthenticated"),
        (status = FORBIDDEN, body = ErrorBody, description = "tenant.forbidden"),
        (status = NOT_FOUND, body = ErrorBody, description = "tenant.not_found, tournament.not_found, tournament.translation_not_found"),
    )
)]
pub async fn delete_translation(
    State(state): State<AppState>,
    member: TenantMember<Organizer>,
    PathParams(path): PathParams<TranslationPath>,
) -> Result<StatusCode, ApiError> {
    let mut tx = state.db.begin().await?;
    let found = db::find(&mut tx, member.tenant, &path.tournament, None)
        .await?
        .ok_or(ApiError::not_found("tournament.not_found"))?;
    if !db::delete_translation(&mut tx, found.id, path.locale).await? {
        return Err(ApiError::not_found("tournament.translation_not_found"));
    }
    let entry = translation_entry(&found, member.user.id, path.locale, true);
    audit::record(&mut tx, entry).await?;
    changes::changed(&mut tx, found.id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Os textos da tradução nos nomes do PUT, para o antes/depois.
fn texts_json(name: &str, description: &str, rules: &str) -> Value {
    json!({ "name": name, "description": description, "rules": rules })
}

/// `tournament.translation_changed` do idioma `locale` (`removed`: a
/// tradução saiu).
fn translation_entry(
    tournament: &StoredTournament,
    by: i64,
    locale: Locale,
    removed: bool,
) -> audit::Entry {
    tournament
        .audit_by(Action::TournamentTranslationChanged, by)
        .detail("locale", locale)
        .detail("removed", removed)
}
