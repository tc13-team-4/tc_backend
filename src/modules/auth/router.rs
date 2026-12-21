use axum::routing::post;
use axum::Router;

use crate::modules::auth::handlers::login;
use crate::state::AppState;

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
}
