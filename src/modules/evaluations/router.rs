use axum::middleware::from_fn;
use axum::routing::post;
use axum::Router;

use crate::modules::evaluations::handlers::create_evaluation_from_interview;
use crate::modules::evaluations::middleware::require_operational_assessor;
use crate::state::AppState;

pub fn evaluations_router() -> Router<AppState> {
    Router::new()
        .route(
            "/interviews/:id/evaluate",
            post(create_evaluation_from_interview),
        )
        .route_layer(from_fn(require_operational_assessor))
}