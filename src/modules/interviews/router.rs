use axum::middleware::from_fn;
use axum::routing::post;
use axum::Router;

use crate::middleware::authorizations::require_internal_recruiter_for_interviews;
use crate::modules::interviews::handlers::create_interview;
use crate::state::AppState;

pub fn interviews_router() -> Router<AppState> {
    Router::new()
        .route("/interviews", post(create_interview))
        .route_layer(from_fn(require_internal_recruiter_for_interviews))
}
