use axum::{routing::get, Router};
use crate::controllers::embed_controller;
use crate::AppState;


pub fn embed_router() -> Router<AppState> {
    Router::new()
        .route("/", get(embed_controller::simple_embed))
        .route("/batch", get(embed_controller::shared_embed))
}
