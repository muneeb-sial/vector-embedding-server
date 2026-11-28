use axum::Router;

mod controllers;
mod routes;
mod dtos;

#[tokio::main]
async fn main() {
    let app = Router::new().nest("/embed", routes::embed_routes::embed_router());
    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
