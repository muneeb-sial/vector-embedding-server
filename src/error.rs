use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::worker::vec_factory::EmbedError;

/// Every error a handler can return; maps itself to an HTTP response.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("text must not be empty")]
    EmptyText,
    #[error("text exceeds the maximum of {max} bytes")]
    TextTooLong { max: usize },
    #[error(transparent)]
    Embed(#[from] EmbedError),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            Self::EmptyText | Self::TextTooLong { .. } => (StatusCode::BAD_REQUEST, self.to_string()),
            Self::Embed(EmbedError::QueueFull) => {
                (StatusCode::SERVICE_UNAVAILABLE, "server is busy, retry later".to_owned())
            }
            // Internal details are logged, never returned to clients.
            Self::Embed(err) => {
                tracing::error!(error = %err, "embedding request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_owned())
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
