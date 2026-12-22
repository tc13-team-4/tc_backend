use axum::middleware::from_fn;
use axum::routing::{get, post, put};
use axum::Router;

use crate::middleware::authorizations::{
    require_hr_director_for_manager_requests, require_hiring_manager_for_manager_requests,
};
use crate::modules::manager_requests::handlers::{
    approve_manager_request, create_manager_request, delete_manager_request,
    get_manager_request, list_manager_requests, reject_manager_request,
    return_manager_request, update_manager_request,
};
use crate::state::AppState;

pub fn manager_requests_router() -> Router<AppState> {
    let manager_routes = Router::new()
        .route("/manager-requests", post(create_manager_request))
        .route(
            "/manager-requests/:id",
            put(update_manager_request).delete(delete_manager_request),
        )
        .route_layer(from_fn(require_hiring_manager_for_manager_requests));
    //these are accessable for both the manager and the hr 
    let reader_routes = Router::new()
        .route("/manager-requests", get(list_manager_requests))
        .route("/manager-requests/:id", get(get_manager_request));

    let hr_routes = Router::new()
        .route("/manager-requests/:id/approve", post(approve_manager_request))
        .route("/manager-requests/:id/reject", post(reject_manager_request))
        .route("/manager-requests/:id/return", post(return_manager_request))
        .route_layer(from_fn(require_hr_director_for_manager_requests));

    Router::new()
        .merge(manager_routes)
        .merge(reader_routes)
        .merge(hr_routes)
}