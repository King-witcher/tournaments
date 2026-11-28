//! A leitura de uma imagem planejada: uma ida ao bucket dela, com o teto do
//! tamanho registrado, e a conferência do que veio.

use super::{MAX_IMAGE_BYTES, Planned};
use crate::shared::{ImageType, ObjectRead, Storage};

/// Por que uma imagem planejada não entrou.
#[derive(Debug)]
pub enum Miss {
    /// O bucket dela não está configurado.
    Off,
    /// O objeto não existe ou não é o que o banco registrou: tentar de novo
    /// não muda.
    Unusable(&'static str),
    /// A ida ao bucket falhou (rede, tempo, erro do serviço).
    Failed(anyhow::Error),
}

/// Lê a imagem do bucket dela e confere o tamanho registrado e o começo do
/// arquivo. Uma ida ao bucket, com o tempo máximo do [`Storage`].
pub async fn read(
    image: &Planned,
    private: Option<&Storage>,
    public: Option<&Storage>,
) -> Result<Vec<u8>, Miss> {
    let storage = if image.folder.public() {
        public
    } else {
        private
    };
    let storage = storage.ok_or(Miss::Off)?;
    let max = image.size.unwrap_or(MAX_IMAGE_BYTES);
    let bytes = match storage.read(&image.key, max).await {
        Ok(ObjectRead::Found(bytes)) => bytes,
        Ok(ObjectRead::Missing) => return Err(Miss::Unusable("não está no bucket")),
        Ok(ObjectRead::TooLarge) => return Err(Miss::Unusable("maior que o registrado")),
        Err(e) => return Err(Miss::Failed(e)),
    };
    if image.size.is_some_and(|size| size != bytes.len()) {
        return Err(Miss::Unusable("menor que o registrado"));
    }
    if !looks_like(image.image_type, &bytes) {
        return Err(Miss::Unusable("o conteúdo não é do tipo registrado"));
    }
    Ok(bytes)
}

/// O arquivo começa como um WebP (`RIFF....WEBP`) ou um JPEG (`FF D8 FF`).
fn looks_like(image_type: ImageType, bytes: &[u8]) -> bool {
    match image_type {
        ImageType::Webp => bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        ImageType::Jpeg => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_must_start_as_the_type_says() {
        assert!(looks_like(ImageType::Webp, b"RIFF\x10\0\0\0WEBPVP8 "));
        assert!(looks_like(ImageType::Jpeg, &[0xFF, 0xD8, 0xFF, 0xE0, 0]));
        assert!(!looks_like(ImageType::Webp, b"<html><script>"));
        assert!(!looks_like(ImageType::Webp, &[0xFF, 0xD8, 0xFF, 0xE0]));
        assert!(!looks_like(ImageType::Jpeg, b"RIFF\x10\0\0\0WEBPVP8 "));
        assert!(!looks_like(ImageType::Jpeg, b"MZ\x90\0"));
        assert!(!looks_like(ImageType::Webp, b"RIFF"));
    }
}
