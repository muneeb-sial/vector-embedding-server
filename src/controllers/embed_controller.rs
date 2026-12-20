use axum::{extract::{Query, State}, http::StatusCode, Json};
use tokio::sync::oneshot;
use crate::worker::vec_factory::Job;
use crate::AppState;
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

pub async fn shared_embed(
    State(tx): State<AppState>,
    Query(query): Query<EmbeddingQuery>,
) -> Result<Json<EmbeddingResponse>, (StatusCode, String)> {
    let (reply, reply_rx) = oneshot::channel();
    tx.try_send(Job { text: query.text.clone(), reply })
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "queue full".to_string()))?;

    let embedding = reply_rx
        .await
        .map_err(|_| internal_error("worker dropped request"))?
        .map_err(internal_error)?;

    Ok(Json(EmbeddingResponse {
        user_id: None,
        text: query.text,
        embeddings: vec![embedding],
    }))
}