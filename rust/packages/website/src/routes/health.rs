use axum::{http::StatusCode, response::IntoResponse, routing::get, Router};

pub fn health_routes() -> Router {
    Router::new().route("/health", get(health_check))
}

async fn health_check() -> impl IntoResponse {
    StatusCode::OK
}
