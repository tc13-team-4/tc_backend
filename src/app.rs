use axum::{
    routing::get,
    Router,
};
use tower_http::services::ServeDir;
use crate::openapi::serve_openapi;
use crate::middleware::auth::authenticate; 
use crate::middleware::role::authorize;
use crate::state::AppState;
use crate::modules::auth::router::auth_router; 
use crate::modules::final_decisions::router::final_decisions_router;
use crate::modules::users::router::users_router;
// i should remmember to change router to their appropriate visibility this is for testing 

pub fn  protected_routes(state : AppState )-> Router<AppState>{
    Router::new()
    .route("/auth", get(health))
    .merge(final_decisions_router())
    // Inner layer runs second (loads Account from Claims).
    .route_layer(axum::middleware::from_fn_with_state(
        state.clone(),
        authorize,
    ))
    // Outer layer runs first (validates JWT and inserts Claims).
    .route_layer(axum::middleware::from_fn_with_state(
        state.clone(),
        authenticate,
    ))
}
pub fn  public_routes(state : AppState )-> Router<AppState>{
    Router::new()
    .merge(auth_router())
    .merge(users_router())
    .route("/openapi.json", get(serve_openapi))
    .route("/health", get(health))
    .nest_service("/", ServeDir::new("static"))

}
pub fn  app(state : AppState )-> Router{
    Router::new()
    .merge(public_routes(state.clone()))
    .merge(protected_routes(state.clone()))
    .with_state(state)
}
    


async fn health() -> &'static str {
    "OK"
}
