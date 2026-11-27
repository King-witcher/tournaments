//! As imagens no bucket privado: o nome do objeto,
//! `feedback/<aleatório>.<ext>` (128 bits em base58, impossível de adivinhar;
//! o feedback ainda não existe quando o upload é pedido), e a conferência por
//! HEAD de que cada upload chegou com o tipo e o tamanho pedidos, antes do
//! envio. O que chegou diferente é descartado.

use sqlx::PgPool;

use super::db::{self, PendingImage};
use crate::shared::{ApiError, ImageType, Storage, token::random_token};

/// Nome novo de objeto para uma imagem de feedback.
pub fn new_key(kind: ImageType) -> String {
    format!("feedback/{}.{}", random_token(), kind.extension())
}

/// Os uploads `ids` pendentes de `user`, na ordem de `ids`, conferidos no
/// bucket. Erros: 404 `feedback.upload_not_found` (de outra pessoa, já usado
/// ou apagado), 409 `feedback.upload_missing` (não chegou), 422
/// `feedback.upload_invalid` (chegou outro tipo ou tamanho; o upload sai).
pub async fn verify(
    db: &PgPool,
    storage: &Storage,
    user: i64,
    ids: &[i64],
) -> Result<Vec<PendingImage>, ApiError> {
    let mut found = db::pending_of(db, user, ids).await?;
    if found.len() != ids.len() {
        return Err(ApiError::not_found("feedback.upload_not_found"));
    }
    found.sort_by_key(|p| ids.iter().position(|id| *id == p.id));
    for pending in &found {
        let info = storage.head(&pending.object_key).await.map_err(|e| {
            tracing::error!(error = %e, "feedback: HEAD no bucket falhou");
            ApiError::internal()
        })?;
        let info = info.ok_or(ApiError::conflict("feedback.upload_missing"))?;
        let expected = (
            Some(pending.content_type.mime()),
            u64::try_from(pending.size).ok(),
        );
        if (info.content_type.as_deref(), Some(info.size)) != expected {
            db::delete_image(db, pending.id).await?;
            return Err(ApiError::invalid("feedback.upload_invalid"));
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_random() {
        let name = new_key(ImageType::Webp);
        let token = name
            .strip_prefix("feedback/")
            .and_then(|rest| rest.strip_suffix(".webp"))
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(token.len(), 22);
        assert_ne!(new_key(ImageType::Webp), name);
    }
}
