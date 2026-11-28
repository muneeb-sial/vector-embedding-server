use axum::{routing::get, Router};
use crate::controllers::embed_controller;


pub fn embed_router() -> Router {
    Router::new()
        .route("/", get(embed_controller::simple_embed))
}