use axum::middleware::from_fn;
use axum::routing::{get, post, put};
use axum::Router;

use crate::middleware::authorizations::{
    require_application_reader, require_hiring_manager_for_application_decision,
    require_hr_director_for_advanced_applications, require_internal_recruiter_for_applications,
};
use crate::modules::applications::handlers::{
    create_application, decide_application_review_as_manager, list_advanced_applications,
    list_application_journeys, list_applications, update_application_review,
};
use crate::state::AppState;

pub fn applications_router() -> Router<AppState> {
    let recruiter_routes = Router::new()
        .route("/applications", post(create_application))
        .route("/applications/:id/review", put(update_application_review))
        .route_layer(from_fn(require_internal_recruiter_for_applications));

    let reader_routes = Router::new()
        .route("/applications", get(list_applications))
        .route_layer(from_fn(require_application_reader));

    let candidate_routes =
        Router::new().route("/applications/journey", get(list_application_journeys));

    let manager_routes = Router::new()
        .route(
            "/applications/:id/review/manager-decision",
            put(decide_application_review_as_manager),
        )
        .route_layer(from_fn(require_hiring_manager_for_application_decision));

    let hr_routes = Router::new()
        .route("/applications/advanced", get(list_advanced_applications))
        .route_layer(from_fn(require_hr_director_for_advanced_applications));

    Router::new()
        .merge(recruiter_routes)
        .merge(reader_routes)
        .merge(candidate_routes)
        .merge(manager_routes)
        .merge(hr_routes)
}
