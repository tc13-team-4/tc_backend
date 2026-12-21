use axum::middleware::from_fn;
use axum::routing::{get, post, put};
use axum::Router;

use crate::modules::applications::handlers::{
    create_application, decide_application_review_as_manager, list_advanced_applications,
    list_applications, update_application_review,
};
use crate::modules::applications::middleware::{
    require_application_reader, require_internal_recruiter,
};
use crate::modules::job_posts::middleware::require_hr_director;
use crate::modules::manager_requests::middleware::require_hiring_manager;
use crate::state::AppState;

pub fn applications_router() -> Router<AppState> {
    let recruiter_routes = Router::new()
        .route("/applications", post(create_application))
        .route("/applications/:id/review", put(update_application_review))
        .route_layer(from_fn(require_internal_recruiter));

    let reader_routes = Router::new()
        .route("/applications", get(list_applications))
        .route_layer(from_fn(require_application_reader));

    let manager_routes = Router::new()
        .route(
            "/applications/:id/review/manager-decision",
            put(decide_application_review_as_manager),
        )
        .route_layer(from_fn(require_hiring_manager));

    let hr_routes = Router::new()
        .route("/applications/advanced", get(list_advanced_applications))
        .route_layer(from_fn(require_hr_director));

    Router::new()
        .merge(recruiter_routes)
        .merge(reader_routes)
        .merge(manager_routes)
        .merge(hr_routes)
}