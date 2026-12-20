use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use ort::ep::CUDA;
use tokio::sync::oneshot;

const DEFAULT_MAX_BATCH: usize = 64;
const DEFAULT_MAX_WAIT_MS: u64 = 20;
const QUEUE_SIZE: usize = 1024;

pub struct Job {
    pub text: String,
    pub reply: oneshot::Sender<Result<Vec<f32>, String>>,
}

fn env_or<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Loads the model on a dedicated thread and returns the sender used to queue jobs.
/// Fails if the model cannot be loaded.
pub fn spawn_worker() -> Result<SyncSender<Job>, String> {
    let (tx, rx) = mpsc::sync_channel::<Job>(QUEUE_SIZE);
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

    // Tunable without a rebuild: MAX_BATCH, MAX_WAIT_MS.
    let max_batch: usize = env_or("MAX_BATCH", DEFAULT_MAX_BATCH);
    let max_wait = Duration::from_millis(env_or("MAX_WAIT_MS", DEFAULT_MAX_WAIT_MS));
    println!("worker: max_batch={max_batch} max_wait={max_wait:?}");

    thread::spawn(move || {
        let model = TextEmbedding::try_new(
            TextInitOptions::new(EmbeddingModel::AllMiniLML6V2)
                .with_execution_providers(vec![
                    CUDA::default().build().error_on_failure(),
                ])
                .with_show_download_progress(true),
        );
        let mut model = match model {
            Ok(m) => {
                let _ = ready_tx.send(Ok(()));
                m
            }
            Err(e) => {
                let _ = ready_tx.send(Err(e.to_string()));
                return;
            }
        };

        // Exits when every sender is dropped.
        while let Ok(first) = rx.recv() {
            let mut batch = vec![first];
            let deadline = Instant::now() + max_wait;

            while batch.len() < max_batch {
                let remaining = deadline.saturating_duration_since(Instant::now());
                match rx.recv_timeout(remaining) {
                    Ok(job) => batch.push(job),
                    Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => break,
                }
            }

            let texts: Vec<&str> = batch.iter().map(|j| j.text.as_str()).collect();
            match model.embed(texts, None) {
                Ok(embeddings) => {
                    for (job, emb) in batch.into_iter().zip(embeddings) {
                        let _ = job.reply.send(Ok(emb));
                    }
                }
                Err(e) => {
                    let msg = e.to_string();
                    for job in batch {
                        let _ = job.reply.send(Err(msg.clone()));
                    }
                }
            }
        }
    });

    ready_rx
        .recv()
        .map_err(|_| "worker thread died during startup".to_string())??;
    Ok(tx)
}
