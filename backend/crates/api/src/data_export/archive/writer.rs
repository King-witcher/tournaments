//! O ZIP, escrito pela crate `zip` num destino que só cresce ([`Tail`]):
//! cada entrada chega inteira (um texto, uma planilha ou uma imagem de até
//! 2 MB), então o cabeçalho dela já sai com o tamanho e o CRC certos, e o
//! que foi escrito pode ir embora na resposta ([`Archive::take`]) antes da
//! entrada seguinte. Assim o arquivo nunca fica inteiro na memória e não usa
//! "data descriptor", que alguns leitores (os que leem em fluxo) não aceitam
//! em entrada sem compressão.
//!
//! Toda entrada passa por [`names::is_safe`] e não repete nome (nem trocando
//! maiúsculas, que no Windows e no macOS é o mesmo arquivo).

use std::{
    collections::HashSet,
    io::{self, Seek, SeekFrom, Write},
    sync::{Arc, Mutex},
};

use anyhow::{Context, bail};
use chrono::{DateTime, Datelike, Timelike, Utc};
use zip::{
    CompressionMethod, ZipWriter,
    write::{PreparedZipFile, SimpleFileOptions},
};

use super::names;

/// O que a crate `zip` escreveu e ainda não saiu, mais o total já escrito.
/// Só cresce: "voltar" a outro ponto do arquivo é erro (a crate só volta em
/// entrada de 4 GB ou mais, que aqui não existe).
#[derive(Clone, Default)]
struct Tail(Arc<Mutex<TailInner>>);

#[derive(Default)]
struct TailInner {
    pending: Vec<u8>,
    written: u64,
}

impl Tail {
    /// O que foi escrito e ainda não saiu.
    fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0.lock().expect("trava do ZIP").pending)
    }
}

impl Write for Tail {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut inner = self.0.lock().expect("trava do ZIP");
        inner.pending.extend_from_slice(buf);
        inner.written += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Tail {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let end = self.0.lock().expect("trava do ZIP").written;
        match to {
            SeekFrom::Start(at) if at == end => Ok(end),
            SeekFrom::Current(0) | SeekFrom::End(0) => Ok(end),
            _ => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "o ZIP da cópia dos dados só cresce",
            )),
        }
    }
}

/// O arquivo em construção.
pub struct Archive {
    zip: ZipWriter<Tail>,
    tail: Tail,
    names: HashSet<String>,
    modified: zip::DateTime,
}

impl Archive {
    /// `now` é a data de todas as entradas.
    pub fn new(now: DateTime<Utc>) -> Self {
        let tail = Tail::default();
        Self {
            zip: ZipWriter::new(tail.clone()),
            tail,
            names: HashSet::new(),
            modified: modified(now),
        }
    }

    /// Uma entrada comprimida (texto, planilha, JSON).
    pub fn deflated(&mut self, name: &str, data: &[u8]) -> anyhow::Result<()> {
        self.add(name, data, CompressionMethod::Deflated)
    }

    /// Uma entrada sem compressão (imagem, que já é comprimida).
    pub fn stored(&mut self, name: &str, data: &[u8]) -> anyhow::Result<()> {
        self.add(name, data, CompressionMethod::Stored)
    }

    /// O que foi escrito desde a última chamada.
    pub fn take(&mut self) -> Vec<u8> {
        self.tail.take()
    }

    /// Fecha o arquivo (o índice das entradas) e devolve o que faltava sair.
    pub fn finish(self) -> anyhow::Result<Vec<u8>> {
        let mut tail = self.zip.finish().context("fechar o ZIP")?;
        Ok(tail.take())
    }

    fn add(&mut self, name: &str, data: &[u8], method: CompressionMethod) -> anyhow::Result<()> {
        if !names::is_safe(name) {
            bail!("nome de entrada recusado: {name:?}");
        }
        if !self.names.insert(name.to_ascii_lowercase()) {
            bail!("nome de entrada repetido: {name:?}");
        }
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .last_modified_time(self.modified)
            .unix_permissions(0o644);
        let file = PreparedZipFile::from_data(name, options, data)
            .with_context(|| format!("preparar {name}"))?;
        self.zip
            .add_prepared_file(file)
            .with_context(|| format!("escrever {name}"))
    }
}

/// A data das entradas, no formato do ZIP (de 1980 a 2107, sem fuso: UTC).
fn modified(now: DateTime<Utc>) -> zip::DateTime {
    u16::try_from(now.year())
        .ok()
        .and_then(|year| {
            zip::DateTime::from_date_and_time(
                year,
                now.month() as u8,
                now.day() as u8,
                now.hour() as u8,
                now.minute() as u8,
                now.second().min(59) as u8,
            )
            .ok()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use super::*;

    fn now() -> DateTime<Utc> {
        "2026-11-28T14:03:22Z".parse().unwrap()
    }

    /// Escreve em pedaços, como a resposta, e lê de volta.
    #[test]
    fn the_pieces_put_together_are_a_zip() {
        let mut archive = Archive::new(now());
        let mut out = Vec::new();
        archive
            .deflated("LEIA-ME.txt", "olá ".repeat(1000).as_bytes())
            .unwrap();
        let first = archive.take();
        assert!(!first.is_empty() && first.len() < 1000, "{}", first.len());
        out.extend(first);
        assert!(archive.take().is_empty());
        archive.stored("imagens/foto.webp", &[7; 5000]).unwrap();
        out.extend(archive.take());
        out.extend(archive.finish().unwrap());

        let mut zip = zip::ZipArchive::new(Cursor::new(out)).unwrap();
        let names: Vec<_> = zip
            .file_names()
            .map(|name| name.unwrap().into_owned())
            .collect();
        assert_eq!(names, ["LEIA-ME.txt", "imagens/foto.webp"]);
        let mut text = String::new();
        zip.by_name("LEIA-ME.txt")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "olá ".repeat(1000));
        let mut image = zip.by_name("imagens/foto.webp").unwrap();
        assert_eq!(image.compression(), CompressionMethod::Stored);
        assert_eq!(image.size(), 5000);
        let mut bytes = Vec::new();
        image.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, [7; 5000]);
    }

    /// Sem "data descriptor": o cabeçalho de cada entrada, que vem antes
    /// dos dados, já tem o tamanho (o bit 3 das flags fica zerado).
    #[test]
    fn each_header_already_has_the_size() {
        let mut archive = Archive::new(now());
        archive.stored("a.webp", &[1; 300]).unwrap();
        let bytes = archive.take();
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
        assert_eq!(flags & 0b1000, 0);
        let size = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!((size(18), size(22)), (300, 300));
    }

    #[test]
    fn unsafe_and_repeated_names_are_refused() {
        let mut archive = Archive::new(now());
        archive.stored("a.txt", b"1").unwrap();
        for name in ["../a.txt", "/a.txt", "a\\b.txt", "a.txt", "A.TXT", ""] {
            assert!(archive.stored(name, b"2").is_err(), "{name:?}");
        }
        // O que foi recusado não deixou nada no arquivo.
        let bytes = archive.finish().unwrap();
        let zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(zip.len(), 1);
    }
}
