use axum::routing::get;
use axum::Router;

use crate::modules::users::handlers::list_users;
use crate::state::AppState;

pub fn users_router() -> Router<AppState> {
    Router::new().route("/users", get(list_users))
}
