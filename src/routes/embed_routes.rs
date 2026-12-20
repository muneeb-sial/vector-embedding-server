use axum::{Router, routing::get};

use crate::{controllers::embed_controller, state::AppState};

pub fn embed_router() -> Router<AppState> {
    Router::new()
        // Both paths hit the shared worker; `/batch` is kept for existing clients and load tests.
        .route("/", get(embed_controller::embed))
        .route("/batch", get(embed_controller::embed))
}
