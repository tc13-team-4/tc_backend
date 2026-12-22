use axum::extract::{Extension, Path, State};
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::models::final_decisions::FinalDecision;
use crate::modules::final_decisions::approval_service::submit_final_decision;
use crate::modules::final_decisions::schemas::FinalDecisionInput;
use crate::state::AppState;

pub async fn submit_manager_decision(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
    Json(input): Json<FinalDecisionInput>,
) -> Result<Json<FinalDecision>, AppError> {
    let decision = submit_final_decision(
        &state.db,
        &account,
        application_id,
        input,
        state.email_sender.as_ref(),
    )
    .await?;
    Ok(Json(decision))
}

pub async fn submit_hr_decision(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
    Json(input): Json<FinalDecisionInput>,
) -> Result<Json<FinalDecision>, AppError> {
    let decision = submit_final_decision(
        &state.db,
        &account,
        application_id,
        input,
        state.email_sender.as_ref(),
    )
    .await?;
    Ok(Json(decision))
}
