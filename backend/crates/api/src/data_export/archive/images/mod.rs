//! As imagens da cópia: só as que o banco diz que a própria pessoa enviou e
//! que ainda existem (a foto de perfil atual, as capturas de tela anexadas,
//! os anexos dos chamados e do feedback dela, e logos, capas e imagens de
//! regras com registro de upload dela sem saída). [`plan`] decide, só com o
//! que veio do banco, quais entram, com que nome e até onde vão os tetos;
//! [`read`] (`read.rs`) lê uma do bucket e confere se é o que o banco
//! registrou.
//!
//! Cuidados: o nome do objeto precisa ter a forma e a pasta do tipo dele
//! antes de ir ao bucket; o tipo vem do banco e só vale WebP e JPEG; o
//! arquivo lido precisa ter o tamanho registrado e começar como o tipo diz
//! (o navegador mandou direto ao bucket: a API nunca viu o conteúdo); e nada
//! do nome dentro do ZIP vem de texto livre.

mod read;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};

pub use read::{Miss, read};

use super::{lang, lang::t, names};
use crate::{
    data_export::{db::Collected, types::ExportLeftOut},
    shared::{ImageType, Locale},
};

/// O maior arquivo que um upload do site pode ter (o teto das capturas de
/// tela e do check de `upload_records`): nenhuma imagem maior é lida.
pub const MAX_IMAGE_BYTES: usize = 2 * 1024 * 1024;

/// Os tetos de uma cópia.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Soma dos tamanhos das imagens.
    pub total_bytes: u64,
    /// Quantidade de imagens.
    pub images: usize,
}

/// A pasta de uma imagem no ZIP (e o bucket em que ela está).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Folder {
    ProfilePhoto,
    Communities,
    Screenshots,
    Tickets,
    Feedback,
}

impl Folder {
    pub const ALL: [Self; 5] = [
        Self::ProfilePhoto,
        Self::Communities,
        Self::Screenshots,
        Self::Tickets,
        Self::Feedback,
    ];

    pub const fn dir(self, l: Locale) -> &'static str {
        match self {
            Self::ProfilePhoto => t(l, "foto-de-perfil", "foto-de-perfil", "profile-photo"),
            Self::Communities => t(l, "comunidades", "comunidades", "communities"),
            Self::Screenshots => t(l, "capturas-de-tela", "capturas-de-pantalla", "screenshots"),
            Self::Tickets => t(l, "chamados", "solicitudes", "tickets"),
            Self::Feedback => t(l, "feedback", "comentarios", "feedback"),
        }
    }

    /// Está no bucket público (o do CDN); as outras, no privado.
    const fn public(self) -> bool {
        matches!(self, Self::ProfilePhoto | Self::Communities)
    }
}

/// Uma imagem que vai ser lida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub folder: Folder,
    /// O nome no bucket.
    pub key: String,
    pub image_type: ImageType,
    /// O tamanho que o banco registrou; `None` na foto de perfil enviada
    /// antes do registro de uploads.
    pub size: Option<usize>,
    /// O caminho dentro do ZIP.
    pub entry: String,
}

/// O que [`plan`] decidiu.
#[derive(Debug, Default)]
pub struct Plan {
    pub images: Vec<Planned>,
    /// A soma dos tamanhos das que entram (a de tamanho desconhecido conta
    /// pelo maior possível).
    pub bytes: u64,
    /// Ficaram fora por passar de um dos tetos.
    pub over_the_limit: usize,
    /// Ficaram fora porque o registro não serve (nome, tipo ou tamanho).
    pub unreadable: usize,
}

/// O que entrou no ZIP: o caminho de cada imagem, pelo nome dela no bucket,
/// e quantas ficaram fora.
#[derive(Debug, Default)]
pub struct Included {
    entries: HashMap<String, String>,
    counts: [usize; Folder::ALL.len()],
    pub left_out: ExportLeftOut,
}

impl Included {
    /// Nada entrou ainda; `left_out` é o que o plano já deixou fora.
    pub fn new(left_out: ExportLeftOut) -> Self {
        Self {
            left_out,
            ..Self::default()
        }
    }

    pub fn add(&mut self, image: Planned) {
        self.counts[image.folder as usize] += 1;
        self.entries.insert(image.key, image.entry);
    }

    /// O caminho no ZIP da imagem `key` do bucket; `None` se não entrou.
    pub fn entry(&self, key: &str) -> Option<String> {
        self.entries.get(key).cloned()
    }

    /// Dos `keys`, os caminhos dos que entraram e quantos ficaram fora.
    pub fn entries(&self, keys: &[String]) -> (Vec<String>, usize) {
        let files: Vec<String> = keys.iter().filter_map(|key| self.entry(key)).collect();
        let left_out = keys.len() - files.len();
        (files, left_out)
    }

    pub const fn count(&self, folder: Folder) -> usize {
        self.counts[folder as usize]
    }

    pub fn total(&self) -> usize {
        self.entries.len()
    }
}

/// Uma imagem candidata, como o banco a descreve.
struct Candidate<'a> {
    folder: Folder,
    /// A pasta do bucket em que um objeto desse tipo fica.
    prefix: &'static str,
    key: &'a str,
    /// `None`: sem registro, o tipo sai da extensão do nome.
    content_type: Option<&'a str>,
    size: Option<i32>,
    /// O nome do arquivo no ZIP, sem o número de ordem nem a extensão.
    stem: String,
}

/// Decide quais imagens entram, na ordem das pastas e, em cada uma, da mais
/// antiga para a mais nova. Passou de um teto, todas as seguintes ficam fora.
pub fn plan(data: &Collected, l: Locale, limits: Limits) -> Plan {
    let mut plan = Plan::default();
    let mut seen = HashSet::new();
    let mut bytes = 0u64;
    let mut order = [0usize; Folder::ALL.len()];
    let mut full = false;
    for candidate in candidates(data, l) {
        if !seen.insert(candidate.key) {
            continue;
        }
        let Some((image_type, size)) = checked(&candidate) else {
            tracing::warn!(
                key = candidate.key,
                "cópia dos dados: registro de imagem recusado"
            );
            plan.unreadable += 1;
            continue;
        };
        let cost = size.unwrap_or(MAX_IMAGE_BYTES) as u64;
        full = full
            || plan.images.len() >= limits.images
            || bytes.saturating_add(cost) > limits.total_bytes;
        if full {
            plan.over_the_limit += 1;
            continue;
        }
        bytes += cost;
        plan.bytes = bytes;
        let folder = candidate.folder;
        let nth = &mut order[folder as usize];
        *nth += 1;
        let ext = image_type.extension();
        let dir = format!("{}/{}", lang::images_dir(l), folder.dir(l));
        let entry = match folder {
            Folder::ProfilePhoto => format!("{dir}/{}.{ext}", folder.dir(l)),
            _ => format!("{dir}/{nth:04}-{}.{ext}", candidate.stem),
        };
        plan.images.push(Planned {
            folder,
            key: candidate.key.to_owned(),
            image_type,
            size,
            entry,
        });
    }
    plan
}

/// O tipo e o tamanho de um candidato, se o registro serve: nome com a
/// forma e a pasta esperadas, WebP ou JPEG, de 1 byte a [`MAX_IMAGE_BYTES`].
fn checked(c: &Candidate<'_>) -> Option<(ImageType, Option<usize>)> {
    if !key_fits(c.key, c.prefix) {
        return None;
    }
    let image_type = match c.content_type {
        Some(mime) => ImageType::from_mime(mime)?,
        None => ImageType::ALL
            .into_iter()
            .find(|t| c.key.ends_with(&format!(".{}", t.extension())))?,
    };
    let size = match c.size {
        Some(size) => Some(
            usize::try_from(size)
                .ok()
                .filter(|s| (1..=MAX_IMAGE_BYTES).contains(s))?,
        ),
        None => None,
    };
    Some((image_type, size))
}

/// O nome do objeto está na pasta do tipo dele e só tem o que os nomes do
/// site têm (letras, dígitos, `-`, `_`, `.` e `/`), sem `..` nem parte vazia.
fn key_fits(key: &str, prefix: &str) -> bool {
    key.len() <= 512
        && key.starts_with(prefix)
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
        && key
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.'))
}

fn candidates<'a>(data: &'a Collected, l: Locale) -> Vec<Candidate<'a>> {
    let mut all = Vec::new();
    let record = |key: &str| data.uploads.iter().find(|u| u.object_key == key);
    if let Some(key) = data.account.avatar_key.as_deref() {
        all.push(Candidate {
            folder: Folder::ProfilePhoto,
            prefix: "avatars/",
            key,
            content_type: record(key).map(|u| u.content_type.as_str()),
            size: record(key).map(|u| u.size),
            stem: String::new(),
        });
    }
    for u in data.uploads.iter().filter(|u| u.released_at.is_none()) {
        let (prefix, word) = match u.kind.as_str() {
            "logo" => ("logos/", "logo"),
            "tenant_cover" | "tournament_cover" => ("covers/", t(l, "capa", "portada", "cover")),
            "rules" => ("rules/", t(l, "regras", "reglas", "rules")),
            // A foto e os anexos entram pelas tabelas deles.
            _ => continue,
        };
        let place = [u.community.as_deref(), u.tournament.as_deref()]
            .into_iter()
            .flatten()
            .map(|slug| names::slug(slug, 30))
            .collect::<Vec<_>>()
            .join("-");
        all.push(Candidate {
            folder: Folder::Communities,
            prefix,
            key: &u.object_key,
            content_type: Some(&u.content_type),
            size: Some(u.size),
            stem: format!("{word}-{place}"),
        });
    }
    for s in &data.screenshots {
        let game = t(l, "partida", "partida", "game");
        all.push(Candidate {
            folder: Folder::Screenshots,
            prefix: "screenshots/",
            key: &s.object_key,
            content_type: Some(&s.content_type),
            size: Some(s.size),
            stem: format!(
                "{}-{}-{}-{game}-{}",
                names::slug(&s.community_slug, 30),
                names::slug(&s.tournament_slug, 30),
                names::slug(&s.match_key, 12),
                s.game
            ),
        });
    }
    for m in &data.ticket_messages {
        let ticket = t(l, "chamado", "solicitud", "ticket");
        let stem = format!(
            "{}-{}-{ticket}-{}",
            names::slug(&m.community_slug, 30),
            names::slug(&m.tournament_slug, 30),
            m.ticket
        );
        all.extend(attachments(
            Folder::Tickets,
            "tickets/",
            (&m.image_keys, &m.image_types, &m.image_sizes),
            &stem,
        ));
    }
    for f in &data.feedback {
        all.extend(attachments(
            Folder::Feedback,
            "feedback/",
            (&f.image_keys, &f.image_types, &f.image_sizes),
            &day(f.at),
        ));
    }
    all
}

/// Os anexos de uma mensagem: as três listas vêm do banco na mesma ordem.
fn attachments<'a>(
    folder: Folder,
    prefix: &'static str,
    (keys, types, sizes): (&'a [String], &'a [String], &'a [i32]),
    stem: &str,
) -> impl Iterator<Item = Candidate<'a>> {
    keys.iter()
        .zip(types)
        .zip(sizes)
        .map(move |((key, content_type), size)| Candidate {
            folder,
            prefix,
            key,
            content_type: Some(content_type),
            size: Some(*size),
            stem: stem.to_owned(),
        })
}

fn day(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d").to_string()
}
