use axum::{extract::Query, http::StatusCode, Json};
use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use ort::ep::CUDA;
use crate::dtos::embeddings_dto::{EmbeddingQuery,EmbeddingResponse};

fn internal_error(e: impl std::fmt::Display) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

pub async fn simple_embed(
    Query(query): Query<EmbeddingQuery>,
) -> Result<Json<EmbeddingResponse>, (StatusCode, String)> {
    let mut embedding_model = TextEmbedding::try_new(
        TextInitOptions::new(EmbeddingModel::AllMiniLML6V2)
            .with_execution_providers(vec![
                CUDA::default().build().error_on_failure(), // crash instead of silently using CPU
            ])
            .with_show_download_progress(true),
    )
    .map_err(internal_error)?;

    let embeddings = embedding_model
        .embed(vec![&query.text], None)
        .map_err(internal_error)?;

    Ok(Json(EmbeddingResponse {
        user_id: None,
        text: query.text,
        embeddings,
    }))
}
