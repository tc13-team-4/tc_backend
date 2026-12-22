use axum::middleware::from_fn;
use axum::routing::{get, post, put};
use axum::Router;

use crate::modules::final_decisions::approval_handlers::{
    submit_hr_decision, submit_manager_decision,
};
use crate::modules::final_decisions::handlers::{
    list_marks, list_revisions, save_draft, save_draft_by_id, submit_mark, submit_mark_by_id,
};
use crate::modules::final_decisions::middleware::{require_hr_director, require_hiring_manager};
use crate::state::AppState;

pub fn final_decisions_router() -> Router<AppState> {
    let marks = Router::new()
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
        .route("/finalist-marks/:mark_id/submit", post(submit_mark_by_id));

    let manager_decisions = Router::new()
        .route(
            "/applications/:application_id/manager-decision",
            post(submit_manager_decision),
        )
        .route_layer(from_fn(require_hiring_manager));

    let hr_decisions = Router::new()
        .route(
            "/applications/:application_id/hr-decision",
            post(submit_hr_decision),
        )
        .route_layer(from_fn(require_hr_director));

    Router::new()
        .merge(marks)
        .merge(manager_decisions)
        .merge(hr_decisions)
}
