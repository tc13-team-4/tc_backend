use axum::middleware::from_fn;
use axum::routing::{patch, post, put};
use axum::Router;

use crate::middleware::authorizations::{
    require_candidate_for_interviews, require_internal_recruiter_for_interviews,
};
use crate::modules::interviews::handlers::{
    create_interview, respond_to_interview, update_interview_schedule,
};
use crate::state::AppState;

pub fn interviews_router() -> Router<AppState> {
    let recruiter_routes = Router::new()
        .route("/interviews", post(create_interview))
        .route("/interviews/:id", patch(update_interview_schedule))
        .route_layer(from_fn(require_internal_recruiter_for_interviews));

    let candidate_routes = Router::new()
        .route("/interviews/:id/response", put(respond_to_interview))
        .route_layer(from_fn(require_candidate_for_interviews));

    Router::new()
        .merge(recruiter_routes)
        .merge(candidate_routes)
}
