//! SQL do feedback (`feedback`), das imagens (`feedback_images`, pendentes ou
//! anexadas), da fila do que sai do bucket (`feedback_image_deletions`,
//! preenchida pelo banco a cada imagem apagada) e da contagem de uploads por
//! pessoa (`feedback_upload_counts`), um arquivo por momento: o pedido de
//! upload (`uploads`), o envio (`sending`), o tratamento (`triage`) e a
//! rotina diária (`sweep`).

mod sending;
mod sweep;
mod triage;
mod uploads;

use super::types::{FeedbackPerson, FeedbackPlace};
use crate::shared::{ApiError, ImageType};

pub use sending::*;
pub use sweep::*;
pub use triage::*;
pub use uploads::*;

pub(super) fn image_type(value: &str) -> Result<ImageType, ApiError> {
    ImageType::from_mime(value).ok_or_else(|| {
        tracing::error!(value, "tipo de imagem de feedback desconhecido no banco");
        ApiError::internal()
    })
}

pub(super) fn person(id: Option<i64>, name: Option<String>) -> Option<FeedbackPerson> {
    Some(FeedbackPerson {
        user_id: id?,
        display_name: name.unwrap_or_default(),
    })
}

pub(super) fn place(slug: Option<String>, name: Option<String>) -> Option<FeedbackPlace> {
    Some(FeedbackPlace {
        slug: slug?,
        name: name?,
    })
}
