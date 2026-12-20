use axum::Router;

mod controllers;
mod routes;
mod dtos;
mod worker;

pub type AppState = std::sync::mpsc::SyncSender<worker::vec_factory::Job>;

#[tokio::main]
async fn main() {
    let tx = worker::vec_factory::spawn_worker().expect("failed to start embedding worker");
    let app = Router::new()
        .nest("/embed", routes::embed_routes::embed_router())
        .with_state(tx);
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", std::env::var("PORT").unwrap_or_else(|_| "5000".into()))).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
