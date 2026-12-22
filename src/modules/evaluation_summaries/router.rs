use axum::routing::get;
use axum::Router;

use crate::modules::evaluation_summaries::handlers::{
    create_evaluation_summary, get_evaluation_summary,
};
use crate::state::AppState;

pub fn evaluation_summaries_router() -> Router<AppState> {
    Router::new().route(
        "/applications/:application_id/evaluation-summaries",
        get(get_evaluation_summary).post(create_evaluation_summary),
    )
}
