use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct EmbeddingQuery {
    pub text: String,
}

#[derive(Serialize)]
pub struct EmbeddingResponse {
    pub text: String,
    pub embeddings: Vec<Vec<f32>>,
    pub user_id: Option<i32>,
}
