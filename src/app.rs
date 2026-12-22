use axum::{
    routing::get,
    Router,
};
use std::{sync::Arc, time::Duration};
use tower_governor::{governor::GovernorConfigBuilder, GovernorLayer};
use tower_http::services::ServeDir;
use crate::openapi::serve_openapi;
use crate::middleware::auth::authenticate; 
use crate::middleware::role::authorize;
use crate::state::AppState;
use crate::modules::auth::router::auth_router; 
use crate::modules::applications::router::applications_router;
use crate::modules::evaluations::router::evaluations_router;
use crate::modules::evaluation_summaries::router::evaluation_summaries_router;
use crate::modules::final_decisions::router::final_decisions_router;
use crate::modules::interviews::router::interviews_router;
use crate::modules::job_posts::router::job_posts_router;
use crate::modules::manager_requests::router::manager_requests_router;
use crate::modules::users::router::users_router;
// i should remmember to change router to their appropriate visibility this is for testing 

pub fn  protected_routes(state : AppState )-> Router<AppState>{
    Router::new()
    .route("/auth", get(health))
    .merge(manager_requests_router())
    .merge(job_posts_router())
    .merge(applications_router())
    .merge(evaluations_router())
    .merge(evaluation_summaries_router())
    .merge(final_decisions_router())
    .merge(interviews_router())
    .merge(users_router())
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
    .route("/openapi.json", get(serve_openapi))
    .route("/health", get(health))
    .nest_service("/", ServeDir::new("static"))

}
pub fn  app(state : AppState )-> Router{
    let governor_config = Arc::new(
        GovernorConfigBuilder::default()
            .per_second(1)
            .burst_size(60)
            .finish()
            .expect("valid rate-limit configuration"),
    );
    let limiter = governor_config.limiter().clone();
    tokio::spawn(async move {
        let mut cleanup = tokio::time::interval(Duration::from_secs(60));
        loop {
            cleanup.tick().await;
            limiter.retain_recent();
        }
    });

    Router::new()
    .merge(public_routes(state.clone()))
    .merge(protected_routes(state.clone()))
    .layer(GovernorLayer {
        config: governor_config,
    })
    .with_state(state)
}
    


async fn health() -> &'static str {
    "OK"
}
