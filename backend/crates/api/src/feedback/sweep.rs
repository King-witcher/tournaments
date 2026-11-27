//! A rotina das imagens de feedback, que o agendador do tempo real chama a
//! cada passada: de hora em hora (a última fica em `feedback_sweeps`), apaga
//! os uploads pedidos e não usados em 3 horas e as contagens das horas
//! passadas, e esvazia a fila de exclusão (`feedback_image_deletions`, que o
//! banco preenche a cada imagem apagada) apagando os objetos do bucket, até
//! mil por requisição. Objeto cuja URL de upload ainda vale fica para a
//! passada seguinte, como nos screenshots.

use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;

use super::db;
use crate::{
    AppState,
    shared::{ApiError, Storage, storage::DELETE_BATCH},
};

/// De hora em hora: os uploads abandonados saem em poucas horas, e a passada
/// sem nada a fazer custa três queries.
const EVERY: Duration = Duration::hours(1);
/// Upload pedido e não usado depois disso não vai mais ser (a URL vale 10
/// minutos).
const PENDING_FOR: Duration = Duration::hours(3);
/// Folga depois do vencimento da URL de upload: o bucket confere a validade
/// pelo relógio dele.
const CLOCK_MARGIN: Duration = Duration::minutes(5);
/// Requisições de exclusão por passada; com mais na fila, a próxima continua.
const BATCHES_PER_PASS: usize = 5;

/// O que uma passada fez.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    /// Uploads nunca usados.
    pub abandoned: u64,
    /// Objetos apagados do bucket.
    pub deleted: usize,
    /// A fila ficou sem nada que já desse para apagar.
    pub drained: bool,
}

/// A rotina, se a última passada tem mais de um dia (ou nunca houve). `None`
/// sem o bucket ou fora da hora.
pub async fn sweep_due(state: &AppState, now: DateTime<Utc>) -> Result<Option<Sweep>, ApiError> {
    let Some(storage) = &state.storage else {
        return Ok(None);
    };
    if db::last_sweep(&state.db)
        .await?
        .is_some_and(|last| now - last < EVERY)
    {
        return Ok(None);
    }
    sweep(&state.db, storage, now).await.map(Some)
}

/// Uma passada em `now`. Marca a passada quando a fila esvazia e quando o
/// bucket falha (a fila espera a próxima hora); só não marca quando sobrou
/// fila pelo limite de requisições.
pub async fn sweep(db: &PgPool, storage: &Storage, now: DateTime<Utc>) -> Result<Sweep, ApiError> {
    let mut done = Sweep {
        abandoned: db::delete_pending_before(db, now - PENDING_FOR).await?,
        ..Sweep::default()
    };
    db::delete_counts_before(db, now - Duration::hours(1)).await?;
    let mut finished = false;
    for _ in 0..BATCHES_PER_PASS {
        let keys = db::queued(db, DELETE_BATCH, now - CLOCK_MARGIN).await?;
        if keys.is_empty() {
            done.drained = true;
            finished = true;
            break;
        }
        let failed = match storage.delete(&keys).await {
            Ok(failed) => failed,
            Err(e) => {
                tracing::error!(error = %e, "feedback: exclusão no bucket falhou");
                finished = true;
                break;
            }
        };
        let gone: Vec<String> = keys.into_iter().filter(|k| !failed.contains(k)).collect();
        db::dequeue(db, &gone).await?;
        done.deleted += gone.len();
        if !failed.is_empty() {
            tracing::warn!(
                failed = failed.len(),
                "feedback: o bucket não apagou alguns objetos"
            );
            finished = true;
            break;
        }
    }
    if finished {
        db::mark_swept(db, now).await?;
    }
    if done != Sweep::default() {
        tracing::info!(?done, "feedback: rotina das imagens");
    }
    Ok(done)
}
