use axum::middleware::from_fn;
use axum::routing::{get, post};
use axum::Router;

use crate::modules::evaluations::handlers::{
    create_evaluation_from_interview, list_application_evaluations,
};
use crate::modules::evaluations::middleware::require_operational_assessor;
use crate::state::AppState;

pub fn evaluations_router() -> Router<AppState> {
    let submit_evaluations = Router::new()
        .route(
            "/interviews/:id/evaluate",
            post(create_evaluation_from_interview),
        )
        .route_layer(from_fn(require_operational_assessor));

    let list_evaluations = Router::new().route(
        "/applications/:application_id/evaluations",
        get(list_application_evaluations),
    );

    Router::new()
        .merge(submit_evaluations)
        .merge(list_evaluations)
}