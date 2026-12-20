//! Vector embedding HTTP server.
//!
//! Layering: `routes` -> `controllers` -> `worker` (model inference on a dedicated thread).

pub mod config;
pub mod controllers;
pub mod dtos;
pub mod error;
pub mod routes;
pub mod state;
pub mod worker;

use axum::{Router, routing::get};

use crate::state::AppState;

/// Builds the application router with all routes and shared state attached.
pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/embed", routes::embed_routes::embed_router())
        .route("/health", get(controllers::health_controller::health))
        .with_state(state)
}
