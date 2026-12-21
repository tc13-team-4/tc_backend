use axum::middleware::from_fn;
use axum::routing::{post, put};
use axum::Router;

use crate::modules::job_posts::handlers::{
    approve_job_post_search_methods, create_job_post, reject_job_post_search_methods,
    update_job_post, update_job_post_search_methods,
};
use crate::modules::job_posts::middleware::{
    require_hr_director, require_internal_recruiter,
};
use crate::state::AppState;

pub fn job_posts_router() -> Router<AppState> {
    let recruiter_routes = Router::new()
        .route("/job-posts", post(create_job_post))
        .route("/job-posts/:id", put(update_job_post))
        .route(
            "/job-posts/:id/search-methods",
            put(update_job_post_search_methods),
        )
        .route_layer(from_fn(require_internal_recruiter));

    let hr_routes = Router::new()
        .route(
            "/job-posts/:id/search-methods/approve",
            post(approve_job_post_search_methods),
        )
        .route(
            "/job-posts/:id/search-methods/reject",
            post(reject_job_post_search_methods),
        )
        .route_layer(from_fn(require_hr_director));

    Router::new().merge(recruiter_routes).merge(hr_routes)
}