use axum::{
    routing::get,
    Router,
};
use tower_http::services::ServeDir;
use crate::openapi::serve_openapi;
use crate::state::AppState;
// app.rs
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/openapi.json", get(serve_openapi))
        .route("/health", get(health))
        .nest_service("/", ServeDir::new("static"))
        .with_state(state)
}


async fn health() -> &'static str {
    "OK"
}
