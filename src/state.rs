use crate::{config::Config, worker::vec_factory::EmbedderHandle};
use std::sync::Arc;

/// Shared, cheaply clonable state handed to every request handler.
#[derive(Clone)]
pub struct AppState {
    pub embedder: EmbedderHandle,
    pub config: Arc<Config>,
}
