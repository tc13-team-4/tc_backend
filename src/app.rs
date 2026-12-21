use axum::{
    routing::get,
    Router,
};
use tower_http::services::ServeDir;
use crate::openapi::serve_openapi;

pub fn app() -> Router {
    Router::new()
        .route("/openapi.json", get(serve_openapi))
        .route("/health", get(health))
        .nest_service("/", ServeDir::new("static"))
}

async fn health() -> &'static str {
    "OK"
}
