use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::models::application_reviews::ReviewStatus;
use crate::models::interviews::{Interview, InterviewStatus};
use crate::modules::interviews::schemas::CreateInterviewInput;
use crate::state::AppState;

#[derive(FromRow)]
struct RoundContext {
    job_post_id: Uuid,
    job_post_version: i32,
}

pub async fn create_interview(
    State(state): State<AppState>,
    Json(input): Json<CreateInterviewInput>,
) -> Result<(StatusCode, Json<Interview>), AppError> {
    let location = normalize_optional(input.location, "location", 255)?;
    let interview_kind = normalize_optional(input.interview_kind, "type", 100)?;

    let mut transaction = state.db.begin().await.map_err(|error| {
        AppError::Internal(format!("failed to begin interview creation: {error}"))
    })?;

    let application = sqlx::query_as::<_, (Uuid, Uuid, i32)>(
        r#"
        SELECT candidate_id, job_post_id, job_post_version
        FROM applications
        WHERE id = $1
        FOR SHARE
        "#,
    )
    .bind(input.application_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to fetch application: {error}")))?
    .ok_or_else(|| AppError::NotFound("application not found".into()))?;

    let review_status = sqlx::query_scalar::<_, ReviewStatus>(
        "SELECT status FROM application_reviews WHERE application_id = $1 FOR SHARE",
    )
    .bind(input.application_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to fetch application review: {error}")))?;

    if review_status != Some(ReviewStatus::Advanced) {
        return Err(AppError::Conflict(
            "only applications with an advanced review can be scheduled for an interview".into(),
        ));
    }

    let round = sqlx::query_as::<_, RoundContext>(
        r#"
        SELECT job_post_id, job_post_version
        FROM evaluation_rounds
        WHERE id = $1
        FOR SHARE
        "#,
    )
    .bind(input.round_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to fetch evaluation round: {error}")))?
    .ok_or_else(|| AppError::NotFound("evaluation round not found".into()))?;

    if round.job_post_id != application.1 || round.job_post_version != application.2 {
        return Err(AppError::BadRequest(
            "evaluation round must match the application's posting version".into(),
        ));
    }

    let evaluator_role =
        sqlx::query_scalar::<_, AccountRole>("SELECT role FROM accounts WHERE id = $1 FOR SHARE")
            .bind(input.evaluator_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| AppError::Internal(format!("failed to fetch evaluator: {error}")))?
            .ok_or_else(|| AppError::NotFound("operational assessor not found".into()))?;

    if evaluator_role != AccountRole::OperationalAssessor {
        return Err(AppError::BadRequest(
            "evaluator_id must reference an operational assessor".into(),
        ));
    }

    let interview_type_exists =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM interview_types WHERE id = $1 FOR KEY SHARE")
            .bind(input.interview_type_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| {
                AppError::Internal(format!("failed to fetch interview type: {error}"))
            })?;

    if interview_type_exists.is_none() {
        return Err(AppError::NotFound("interview type not found".into()));
    }

    let interview = sqlx::query_as::<_, Interview>(
        r#"
        INSERT INTO interviews (
            round_id, application_id, candidate_id, job_post_id, job_post_version,
            interview_type_id, evaluator_id, scheduled_at, status, location, type
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id, round_id, application_id, candidate_id, job_post_id,
                  job_post_version, interview_type_id, evaluator_id, scheduled_at,
                  status, location, type AS interview_kind, created_at, updated_at
        "#,
    )
    .bind(input.round_id)
    .bind(input.application_id)
    .bind(application.0)
    .bind(application.1)
    .bind(application.2)
    .bind(input.interview_type_id)
    .bind(input.evaluator_id)
    .bind(input.scheduled_at)
    .bind(InterviewStatus::Scheduled)
    .bind(location)
    .bind(interview_kind)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to create interview: {error}")))?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit interview creation: {error}"))
    })?;

    Ok((StatusCode::CREATED, Json(interview)))
}

fn normalize_optional(
    value: Option<String>,
    field: &str,
    max_length: usize,
) -> Result<Option<String>, AppError> {
    value
        .map(|value| {
            let value = value.trim();
            if value.is_empty() {
                return Ok(None);
            }
            if value.chars().count() > max_length {
                return Err(AppError::BadRequest(format!(
                    "{field} must be at most {max_length} characters"
                )));
            }
            Ok(Some(value.to_owned()))
        })
        .transpose()
        .map(Option::flatten)
}
