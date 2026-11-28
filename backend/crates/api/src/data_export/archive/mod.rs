//! O ZIP da cópia dos dados, montado em fluxo: uma tarefa lê uma imagem por
//! vez do bucket, escreve a entrada e entrega o que escreveu ao corpo da
//! resposta por um canal de um lugar só; depois vêm as planilhas, o
//! `conta.txt`, o `dados.json` e, por último, o LEIA-ME, que diz o que entrou
//! e o que ficou de fora. Na memória ficam os dados do banco, uma imagem e o
//! pedaço à espera de sair, nunca o arquivo inteiro.
//!
//! - `images`: quais imagens entram, os tetos e a leitura conferida.
//! - `writer`: o ZIP (crate `zip`), com nomes de entrada conferidos.
//! - `names`: a forma segura de um nome de entrada.
//! - `csv` e `sheets`: as planilhas, com fórmula neutralizada.
//! - `text`: o LEIA-ME e o `conta.txt`.
//! - `lang`: as palavras em pt, es e en.
//!
//! O que para a tarefa: quem baixa foi embora ou parou de ler
//! ([`STALL`]), o tempo máximo ([`deadline`]) ou um erro ao escrever. Em
//! todos, o corpo termina com erro e a conexão cai sem o fim do arquivo: o
//! navegador vê o download falhar, nunca um ZIP cortado que parece inteiro.
//! Uma imagem que falha não para nada: fica fora e o LEIA-ME conta.

mod csv;
mod images;
mod lang;
mod names;
mod sheets;
mod text;
mod writer;

use std::{io, time::Duration};

use axum::body::{Body, Bytes};
use chrono::{DateTime, Utc};
use futures_util::stream;
use tokio::sync::mpsc;

pub use images::{Included, Limits};
pub use lang::zip_name;

use self::{
    images::{Miss, Plan},
    writer::Archive,
};
use super::{db::Collected, file, running::Slot, types::ExportLeftOut};
use crate::{
    auth::SessionInfo,
    shared::{Locale, Storage},
};

/// Os tetos de uma cópia: 300 MB de imagens (de até 2 MB cada) e 2000
/// imagens. O que passa fica fora, e o LEIA-ME diz quantas.
pub const LIMITS: Limits = Limits {
    total_bytes: 300 * 1024 * 1024,
    images: 2000,
};
/// Idas ao bucket que podem falhar numa cópia (rede, tempo, erro do
/// serviço) antes de ela desistir das imagens que faltam: com o bucket fora
/// do ar, a cópia sai sem imagens em vez de esperar o tempo de cada uma.
const MAX_FAILED_READS: usize = 5;
/// Imagens seguidas que podem ficar fora (por falha ou por não serem o que o
/// banco registrou) antes de a cópia desistir das que faltam: com a
/// credencial do bucket errada, toda leitura responde "não existe", e a cópia
/// não insiste em milhares delas.
const MAX_MISSES_IN_A_ROW: usize = 5;
/// O tamanho de cada pedaço entregue à resposta.
const PIECE: usize = 64 * 1024;
/// Quanto a tarefa espera quem baixa aceitar um pedaço.
const STALL: Duration = Duration::from_secs(30);
/// O tempo máximo de uma cópia sem imagens, do começo ao fim do download.
const BASE_DEADLINE: Duration = Duration::from_secs(3 * 60);
/// A vazão que o tempo máximo dá às imagens: 256 KB por segundo (2 Mbps).
const MIN_BYTES_PER_SEC: u64 = 256 * 1024;

/// O tempo máximo de uma cópia com `image_bytes` de imagens: 3 minutos e o
/// que as imagens levam a 2 Mbps (23 minutos com os 300 MB do teto). Passou
/// disso, a tarefa para e a vaga volta: quem baixa devagar de propósito não
/// segura uma das duas vagas do site por mais que isso.
fn deadline(image_bytes: u64) -> Duration {
    BASE_DEADLINE + Duration::from_secs(image_bytes / MIN_BYTES_PER_SEC)
}

/// O que uma cópia precisa: os dados já lidos do banco e os buckets.
pub struct Job {
    pub data: Collected,
    pub sessions: Vec<SessionInfo>,
    pub locale: Locale,
    pub now: DateTime<Utc>,
    /// O bucket privado (capturas de tela, anexos).
    pub private: Option<Storage>,
    /// O bucket público (foto, logos, capas, regras).
    pub public: Option<Storage>,
    pub limits: Limits,
}

/// O que a tarefa manda ao corpo da resposta. Sem o `End`, o corpo acaba em
/// erro: vale para o erro, para o tempo esgotado e para um pânico da tarefa.
enum Piece {
    Data(Bytes),
    End,
}

/// Por que a tarefa parou antes do fim.
enum Stop {
    /// Quem baixava fechou a conexão ou parou de ler.
    Gone,
    Failed(anyhow::Error),
}

impl From<anyhow::Error> for Stop {
    fn from(e: anyhow::Error) -> Self {
        Self::Failed(e)
    }
}

/// Começa a montar o ZIP numa tarefa, que segura a vaga `slot` até acabar,
/// e devolve o corpo da resposta.
pub fn stream(job: Job, slot: Slot) -> Body {
    let (tx, rx) = mpsc::channel(1);
    tokio::spawn(async move {
        let slot = slot;
        let plan = images::plan(&job.data, job.locale, job.limits);
        match tokio::time::timeout(deadline(plan.bytes), write(job, plan, &tx)).await {
            Ok(Ok(())) => {
                // A vaga volta antes do fim do corpo: quem acabou de baixar
                // e pede outra cópia não encontra a própria ainda em
                // andamento, e quem parou de ler no último pedaço não a
                // segura.
                drop(slot);
                let _ = tokio::time::timeout(STALL, tx.send(Piece::End)).await;
            }
            Ok(Err(Stop::Gone)) => tracing::debug!("cópia dos dados: o download parou"),
            Ok(Err(Stop::Failed(e))) => {
                tracing::error!(error = format!("{e:#}"), "cópia dos dados interrompida");
            }
            Err(_) => tracing::warn!("cópia dos dados: passou do tempo máximo"),
        }
    });
    body(rx)
}

/// O corpo da resposta: os pedaços que chegam por `rx`. Só o `End` o termina
/// bem; o canal fechado antes dele é erro, e a conexão cai.
fn body(rx: mpsc::Receiver<Piece>) -> Body {
    Body::from_stream(stream::unfold(Some(rx), |rx| async {
        let mut rx = rx?;
        match rx.recv().await {
            Some(Piece::Data(bytes)) => Some((Ok(bytes), Some(rx))),
            Some(Piece::End) => None,
            None => Some((Err(io::Error::other("cópia dos dados interrompida")), None)),
        }
    }))
}

/// Entrega `bytes` à resposta, em pedaços de [`PIECE`].
async fn send(tx: &mpsc::Sender<Piece>, bytes: Vec<u8>) -> Result<(), Stop> {
    let mut bytes = Bytes::from(bytes);
    while !bytes.is_empty() {
        let piece = bytes.split_to(PIECE.min(bytes.len()));
        match tokio::time::timeout(STALL, tx.send(Piece::Data(piece))).await {
            Ok(Ok(())) => {}
            Ok(Err(_)) | Err(_) => return Err(Stop::Gone),
        }
    }
    Ok(())
}

/// Monta o ZIP inteiro, entregando cada entrada assim que ela fica pronta.
async fn write(job: Job, plan: Plan, tx: &mpsc::Sender<Piece>) -> Result<(), Stop> {
    let Job {
        data,
        sessions,
        locale,
        now,
        private,
        public,
        limits,
    } = job;
    let mut archive = Archive::new(now);

    let mut included = Included::new(ExportLeftOut {
        over_the_limit: plan.over_the_limit,
        unreadable: plan.unreadable,
    });
    let (mut failed, mut in_a_row) = (0, 0);
    for image in plan.images {
        // Sem ninguém baixando, nenhuma imagem a mais é lida do bucket (uma
        // sequência de imagens que faltam não passaria pelo `send`).
        if tx.is_closed() {
            return Err(Stop::Gone);
        }
        if failed >= MAX_FAILED_READS || in_a_row >= MAX_MISSES_IN_A_ROW {
            included.left_out.unreadable += 1;
            continue;
        }
        match images::read(&image, private.as_ref(), public.as_ref()).await {
            Ok(bytes) => {
                archive.stored(&image.entry, &bytes)?;
                drop(bytes);
                in_a_row = 0;
                included.add(image);
                send(tx, archive.take()).await?;
            }
            Err(miss) => {
                included.left_out.unreadable += 1;
                match miss {
                    Miss::Off => {}
                    Miss::Unusable(why) => {
                        in_a_row += 1;
                        tracing::warn!(key = image.key, why, "cópia dos dados: imagem fora");
                    }
                    Miss::Failed(e) => {
                        failed += 1;
                        in_a_row += 1;
                        tracing::warn!(
                            key = image.key,
                            error = format!("{e:#}"),
                            "cópia dos dados: imagem não lida"
                        );
                    }
                }
            }
        }
    }

    let export = file::assemble(data, sessions, locale, now, &included);
    let mut sheets = sheets::all(&export, locale);
    for doc in &mut sheets {
        // Escrita, a planilha sai da memória; o LEIA-ME só usa o resto.
        let bytes = std::mem::take(&mut doc.bytes);
        archive.deflated(&doc.entry, &bytes)?;
        send(tx, archive.take()).await?;
    }
    archive.deflated(lang::account_file(locale), &text::account(&export, locale))?;
    let json = serde_json::to_vec_pretty(&export).map_err(anyhow::Error::from)?;
    archive.deflated(lang::json_file(locale), &json)?;
    drop(json);
    send(tx, archive.take()).await?;
    let readme = text::readme(&export, locale, &sheets, &included, limits);
    archive.deflated(lang::readme_file(locale), &readme)?;
    send(tx, archive.finish()?).await
}

#[cfg(test)]
mod tests {
    use http_body_util::BodyExt;

    use super::*;

    #[tokio::test]
    async fn the_body_ends_well_only_with_the_end() {
        let (tx, rx) = mpsc::channel(4);
        send(&tx, vec![1; PIECE + 10]).await.ok().unwrap();
        tx.send(Piece::End).await.ok().unwrap();
        let whole = body(rx).collect().await.unwrap().to_bytes();
        assert_eq!(whole.len(), PIECE + 10);
    }

    /// A tarefa que para no meio (erro, tempo, pânico) larga o canal sem o
    /// `End`: o corpo acaba em erro, e quem baixa não recebe um ZIP cortado
    /// como se fosse inteiro.
    #[tokio::test]
    async fn the_body_fails_when_the_task_stops_midway() {
        let (tx, rx) = mpsc::channel(4);
        send(&tx, vec![1; 100]).await.ok().unwrap();
        drop(tx);
        assert!(body(rx).collect().await.is_err());
    }

    #[test]
    fn the_deadline_grows_with_the_images() {
        assert_eq!(deadline(0), Duration::from_secs(3 * 60));
        assert_eq!(
            deadline(LIMITS.total_bytes),
            Duration::from_secs(3 * 60 + 1200)
        );
    }

    #[tokio::test]
    async fn sending_stops_when_nobody_is_reading() {
        let (tx, rx) = mpsc::channel(1);
        drop(rx);
        assert!(matches!(send(&tx, vec![1; 10]).await, Err(Stop::Gone)));
    }
}
