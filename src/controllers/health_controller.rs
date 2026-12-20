use axum::http::StatusCode;

/// Liveness probe for load balancers and orchestrators.
pub async fn health() -> StatusCode {
    StatusCode::OK
}
