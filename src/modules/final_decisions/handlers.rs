use axum::extract::{Extension, Path, State};
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::models::finalist_criterion_marks::{
    FinalistCriterionMark, FinalistCriterionMarkRevision,
};
use crate::modules::final_decisions::schemas::{
    ApplicationFinalistMarksResponse, SaveDraftRequest, SubmitMarkRequest,
};
use crate::modules::final_decisions::service;
use crate::state::AppState;

pub async fn save_draft(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path((application_id, criterion)): Path<(Uuid, String)>,
    Json(payload): Json<SaveDraftRequest>,
) -> Result<Json<FinalistCriterionMark>, AppError> {
    let mark = service::save_draft(&state.db, &account, application_id, &criterion, payload).await?;
    Ok(Json(mark))
}

pub async fn submit_mark(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path((application_id, criterion)): Path<(Uuid, String)>,
    Json(payload): Json<SubmitMarkRequest>,
) -> Result<Json<FinalistCriterionMark>, AppError> {
    let mark =
        service::submit_mark(&state.db, &account, application_id, &criterion, payload).await?;
    Ok(Json(mark))
}

pub async fn save_draft_by_id(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(mark_id): Path<Uuid>,
    Json(payload): Json<SaveDraftRequest>,
) -> Result<Json<FinalistCriterionMark>, AppError> {
    let mark = service::save_draft_by_id(&state.db, &account, mark_id, payload).await?;
    Ok(Json(mark))
}

pub async fn submit_mark_by_id(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(mark_id): Path<Uuid>,
    Json(payload): Json<SubmitMarkRequest>,
) -> Result<Json<FinalistCriterionMark>, AppError> {
    let mark = service::submit_mark_by_id(&state.db, &account, mark_id, payload).await?;
    Ok(Json(mark))
}

pub async fn list_marks(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
) -> Result<Json<ApplicationFinalistMarksResponse>, AppError> {
    let response = service::list_marks(&state.db, &account, application_id).await?;
    Ok(Json(response))
}

pub async fn list_revisions(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path((application_id, criterion)): Path<(Uuid, String)>,
) -> Result<Json<Vec<FinalistCriterionMarkRevision>>, AppError> {
    let revisions =
        service::list_revisions(&state.db, &account, application_id, &criterion).await?;
    Ok(Json(revisions))
}
