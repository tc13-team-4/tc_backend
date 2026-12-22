use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::models::evaluation_summaries::EvaluationSummary;
use crate::modules::evaluation_summaries::schemas::CreateEvaluationSummaryInput;
use crate::modules::evaluation_summaries::service;
use crate::state::AppState;

pub async fn create_evaluation_summary(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
    Json(input): Json<CreateEvaluationSummaryInput>,
) -> Result<(StatusCode, Json<EvaluationSummary>), AppError> {
    let summary =
        service::create_evaluation_summary(&state.db, &account, application_id, input).await?;
    Ok((StatusCode::CREATED, Json(summary)))
}

pub async fn get_evaluation_summary(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
) -> Result<Json<EvaluationSummary>, AppError> {
    let summary = service::get_evaluation_summary(&state.db, &account, application_id).await?;
    Ok(Json(summary))
}
