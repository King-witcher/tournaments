//! As imagens de uma mensagem: o nome do objeto no bucket privado,
//! `tickets/<comunidade>/<torneio>/<aleatório>.<ext>` (os slugs de quando foi
//! enviada; os 128 bits aleatórios fazem o nome impossível de adivinhar e
//! único mesmo se outra comunidade pegar o slug), e a conferência dos uploads
//! antes de irem com uma mensagem: são de quem escreve, deste torneio, ainda
//! sem mensagem, e chegaram ao bucket com o tipo e o tamanho pedidos (o HEAD é
//! uma ida à rede, feita antes da transação). O que chegou diferente é
//! descartado (a linha sai e o objeto vai para a fila de exclusão).

use sqlx::PgPool;

use super::db::{self, PendingImage};
use crate::{
    shared::{ApiError, ImageType, Storage, token::random_token},
    tenants::TenantId,
    tournaments::TournamentId,
};

/// Nome novo de objeto para uma imagem de chamado do torneio.
pub fn new_key(tenant: &str, tournament: &str, kind: ImageType) -> String {
    let token = random_token();
    format!("tickets/{tenant}/{tournament}/{token}.{}", kind.extension())
}

/// Os uploads `ids` de `user` no torneio, conferidos no bucket. Vale o upload
/// cuja URL já venceu: o que importa é o arquivo ter chegado enquanto ela
/// valia, e quem escreve uma mensagem longa depois de anexar não perde as
/// imagens (como o screenshot). Erros: 422 `ticket.image_not_found` (de outra
/// pessoa, de outro torneio, já usado, apagado pela rotina depois de um dia,
/// ou repetido), 409 `ticket.upload_missing` (não chegou), 422
/// `ticket.upload_invalid` (chegou outro tipo ou tamanho). A conexão do pool
/// não fica presa durante os HEADs.
pub async fn verify(
    db: &PgPool,
    storage: &Storage,
    (tenant, tournament): (TenantId, TournamentId),
    user: i64,
    ids: &[i64],
) -> Result<Vec<PendingImage>, ApiError> {
    let found = {
        let mut conn = db.acquire().await?;
        db::pending(&mut conn, tenant, tournament, user, ids).await?
    };
    let mut unique = ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    if found.len() != ids.len() || unique.len() != ids.len() {
        return Err(ApiError::invalid("ticket.image_not_found"));
    }
    for image in &found {
        let info = storage.head(&image.object_key).await.map_err(|e| {
            tracing::error!(error = %e, "chamados: HEAD no bucket falhou");
            ApiError::internal()
        })?;
        let info = info.ok_or(ApiError::conflict("ticket.upload_missing"))?;
        let expected = (
            Some(image.content_type.mime()),
            u64::try_from(image.size).ok(),
        );
        if (info.content_type.as_deref(), Some(info.size)) != expected {
            db::delete_upload(&mut *db.acquire().await?, image.id).await?;
            return Err(ApiError::invalid("ticket.upload_invalid"));
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_has_the_folders_and_a_random_part() {
        let name = new_key("quake-br", "copa", ImageType::Webp);
        let token = name
            .strip_prefix("tickets/quake-br/copa/")
            .and_then(|rest| rest.strip_suffix(".webp"))
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(token.len(), 22);
        assert_ne!(new_key("quake-br", "copa", ImageType::Webp), name);
    }
}
