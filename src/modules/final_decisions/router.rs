use axum::routing::{get, post, put};
use axum::Router;

use crate::modules::final_decisions::handlers::{
    list_marks, list_revisions, save_draft, save_draft_by_id, submit_mark, submit_mark_by_id,
};
use crate::state::AppState;

pub fn final_decisions_router() -> Router<AppState> {
    Router::new()
        .route(
            "/applications/:application_id/finalist-marks",
            get(list_marks),
        )
        .route(
            "/applications/:application_id/finalist-marks/:criterion/draft",
            put(save_draft),
        )
        .route(
            "/applications/:application_id/finalist-marks/:criterion/submit",
            post(submit_mark),
        )
        .route(
            "/applications/:application_id/finalist-marks/:criterion/revisions",
            get(list_revisions),
        )
        .route("/finalist-marks/:mark_id/draft", put(save_draft_by_id))
        .route("/finalist-marks/:mark_id/submit", post(submit_mark_by_id))
}
