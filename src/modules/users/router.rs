use axum::routing::{delete, get};
use axum::Router;

use crate::modules::users::handlers::{delete_user, list_users};
use crate::state::AppState;

pub fn users_router() -> Router<AppState> {
    Router::new()
        .route("/users", get(list_users))
        .route("/users/:id", delete(delete_user))
}
