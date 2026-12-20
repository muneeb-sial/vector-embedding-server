use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError},
    thread,
    time::Instant,
};

use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use ort::ep::CUDA;
use tokio::sync::oneshot;

use crate::config::Config;

#[derive(Debug, thiserror::Error)]
pub enum EmbedError {
    #[error("failed to start embedding worker: {0}")]
    Startup(String),
    #[error("embedding queue is full")]
    QueueFull,
    #[error("embedding worker is unavailable")]
    WorkerGone,
    #[error("model inference failed: {0}")]
    Inference(String),
}

type Reply = oneshot::Sender<Result<Vec<f32>, EmbedError>>;

struct Job {
    text: String,
    reply: Reply,
}

/// Cheaply clonable handle for submitting texts to the embedding worker thread.
///
/// The model lives on one dedicated thread; requests are queued and embedded in batches.
/// The worker exits once every handle has been dropped.
#[derive(Clone)]
pub struct EmbedderHandle {
    tx: SyncSender<Job>,
}

impl EmbedderHandle {
    /// Loads the model on a new thread and returns once it is ready.
    /// This blocks until the model is loaded; call it via `spawn_blocking` from async code.
    pub fn spawn(config: &Config) -> Result<Self, EmbedError> {
        let (tx, rx) = mpsc::sync_channel::<Job>(config.queue_size);
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), EmbedError>>();
        let (max_batch, max_wait) = (config.max_batch.max(1), config.max_wait);

        thread::Builder::new()
            .name("embedding-worker".into())
            .spawn(move || match load_model() {
                Ok(model) => {
                    let _ = ready_tx.send(Ok(()));
                    run(model, rx, max_batch, max_wait);
                }
                Err(err) => {
                    let _ = ready_tx.send(Err(err));
                }
            })
            .map_err(|e| EmbedError::Startup(e.to_string()))?;

        ready_rx
            .recv()
            .map_err(|_| EmbedError::Startup("worker thread died during startup".into()))??;

        tracing::info!(max_batch, ?max_wait, queue_size = config.queue_size, "embedding worker ready");
        Ok(Self { tx })
    }

    /// Queues `text` and waits for its embedding. Never blocks the async runtime.
    pub async fn embed(&self, text: String) -> Result<Vec<f32>, EmbedError> {
        let (reply, reply_rx) = oneshot::channel();
        self.tx.try_send(Job { text, reply }).map_err(|e| match e {
            TrySendError::Full(_) => EmbedError::QueueFull,
            TrySendError::Disconnected(_) => EmbedError::WorkerGone,
        })?;
        reply_rx.await.map_err(|_| EmbedError::WorkerGone)?
    }
}

fn load_model() -> Result<TextEmbedding, EmbedError> {
    TextEmbedding::try_new(
        TextInitOptions::new(EmbeddingModel::AllMiniLML6V2)
            .with_execution_providers(vec![
                // Fail loudly instead of silently falling back to CPU.
                CUDA::default().build().error_on_failure(),
            ])
            .with_show_download_progress(true),
    )
    .map_err(|e| EmbedError::Startup(e.to_string()))
}

/// Worker loop: gathers up to `max_batch` jobs (or waits `max_wait`) and embeds them together.
fn run(mut model: TextEmbedding, rx: Receiver<Job>, max_batch: usize, max_wait: std::time::Duration) {
    while let Ok(first) = rx.recv() {
        let batch = collect_batch(first, &rx, max_batch, max_wait);
        let texts: Vec<&str> = batch.iter().map(|job| job.text.as_str()).collect();

        match model.embed(texts, None) {
            Ok(embeddings) => {
                for (job, embedding) in batch.into_iter().zip(embeddings) {
                    let _ = job.reply.send(Ok(embedding));
                }
            }
            Err(err) => {
                let msg = err.to_string();
                for job in batch {
                    let _ = job.reply.send(Err(EmbedError::Inference(msg.clone())));
                }
            }
        }
    }
    tracing::info!("embedding worker shut down");
}

fn collect_batch(first: Job, rx: &Receiver<Job>, max_batch: usize, max_wait: std::time::Duration) -> Vec<Job> {
    let mut batch = Vec::with_capacity(max_batch);
    batch.push(first);
    let deadline = Instant::now() + max_wait;

    while batch.len() < max_batch {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(job) => batch.push(job),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
        }
    }
    batch
}
