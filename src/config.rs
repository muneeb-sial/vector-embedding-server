use std::{env, net::SocketAddr, str::FromStr, time::Duration};

#[derive(Debug, thiserror::Error)]
#[error("invalid value {value:?} for environment variable {key}")]
pub struct ConfigError {
    key: &'static str,
    value: String,
}

/// Runtime configuration, read once at startup from the environment.
#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    /// Maximum number of texts embedded in one model call.
    pub max_batch: usize,
    /// How long the worker waits to fill a batch after the first request.
    pub max_wait: Duration,
    /// Pending-request capacity before the server sheds load with 503.
    pub queue_size: usize,
    /// Maximum accepted input length in bytes.
    pub max_text_bytes: usize,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let port: u16 = var_or("PORT", 5000)?;
        Ok(Self {
            bind_addr: SocketAddr::from(([0, 0, 0, 0], port)),
            max_batch: var_or("MAX_BATCH", 64)?,
            max_wait: Duration::from_millis(var_or("MAX_WAIT_MS", 20)?),
            queue_size: var_or("QUEUE_SIZE", 1024)?,
            max_text_bytes: var_or("MAX_TEXT_BYTES", 8192)?,
        })
    }
}

/// Reads `key`, falling back to `default` when unset. A set but unparsable value is an error.
fn var_or<T: FromStr>(key: &'static str, default: T) -> Result<T, ConfigError> {
    match env::var(key) {
        Ok(value) => value.parse().map_err(|_| ConfigError { key, value }),
        Err(_) => Ok(default),
    }
}
