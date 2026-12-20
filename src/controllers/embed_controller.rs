use axum::{
    Json,
    extract::{Query, State},
};

use crate::{
    dtos::embeddings_dto::{EmbeddingQuery, EmbeddingResponse},
    error::AppError,
    state::AppState,
};

/// Embeds `text` through the shared, batching model worker.
pub async fn embed(
    State(state): State<AppState>,
    Query(query): Query<EmbeddingQuery>,
) -> Result<Json<EmbeddingResponse>, AppError> {
    validate(&query.text, state.config.max_text_bytes)?;

    let embedding = state.embedder.embed(query.text.clone()).await?;

    Ok(Json(EmbeddingResponse {
        user_id: None,
        text: query.text,
        embeddings: vec![embedding],
    }))
}

fn validate(text: &str, max_bytes: usize) -> Result<(), AppError> {
    if text.trim().is_empty() {
        return Err(AppError::EmptyText);
    }
    if text.len() > max_bytes {
        return Err(AppError::TextTooLong { max: max_bytes });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_text() {
        assert!(matches!(validate("   ", 10), Err(AppError::EmptyText)));
    }

    #[test]
    fn rejects_oversized_text() {
        assert!(matches!(validate("hello world", 5), Err(AppError::TextTooLong { max: 5 })));
    }

    #[test]
    fn accepts_valid_text() {
        assert!(validate("hello", 10).is_ok());
    }
}
