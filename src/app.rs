use axum::{
    routing::get,
    Router,
};

pub fn app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn health() -> &'static str {
    "OK"
}
