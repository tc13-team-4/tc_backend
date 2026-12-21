use axum::middleware::from_fn;
use axum::routing::{post, put};
use axum::Router;

use crate::modules::manager_requests::handlers::{
    create_manager_request, delete_manager_request, update_manager_request,
};
use crate::modules::manager_requests::middleware::require_hiring_manager;
use crate::state::AppState;

pub fn manager_requests_router() -> Router<AppState> {
    Router::new()
        .route("/manager-requests", post(create_manager_request))
        .route(
            "/manager-requests/:id",
            put(update_manager_request).delete(delete_manager_request),
        )
        .route_layer(from_fn(require_hiring_manager))
}