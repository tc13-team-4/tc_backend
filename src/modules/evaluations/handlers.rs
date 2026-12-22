use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::{Account, AccountRole};
use crate::models::evaluations::Evaluation;
use crate::models::interviews::InterviewResponseStatus;
use crate::modules::auth::jwt::Claims;
use crate::modules::evaluations::schemas::CreateEvaluationInput;
use crate::state::AppState;

fn validate_evaluation(input: &CreateEvaluationInput) -> Result<i32, AppError> {
    let skill = input.skill_assessed.trim();
    if skill.is_empty() || skill.chars().count() > 255 {
        return Err(AppError::BadRequest(
            "skill_assessed must be between 1 and 255 characters".into(),
        ));
    }

    let max_score = input.max_score.unwrap_or(10);
    if max_score <= 0 {
        return Err(AppError::BadRequest(
            "max_score must be greater than zero".into(),
        ));
    }
    if input
        .score
        .is_some_and(|score| score < 0 || score > max_score)
    {
        return Err(AppError::BadRequest(
            "score must be between zero and max_score".into(),
        ));
    }
    if input.observations.trim().is_empty() {
        return Err(AppError::BadRequest(
            "observations must not be empty".into(),
        ));
    }
    if input.reasoning.trim().is_empty() {
        return Err(AppError::BadRequest(
            "reasoning must not be empty".into(),
        ));
    }

    if let Some(assessment) = input.overall_assessment.as_deref() {
        if !matches!(
            assessment.trim(),
            "excellent" | "good" | "average" | "poor"
        ) {
            return Err(AppError::BadRequest(
                "overall_assessment must be excellent, good, average, or poor".into(),
            ));
        }
    }

    Ok(max_score)
}

pub async fn create_evaluation_from_interview(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(interview_id): Path<Uuid>,
    Json(input): Json<CreateEvaluationInput>,
) -> Result<(StatusCode, Json<Evaluation>), AppError> {
    if claims.role != AccountRole::OperationalAssessor {
        return Err(AppError::Forbidden(
            "only operational assessors can submit evaluations".into(),
        ));
    }
    let evaluator_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;
    let max_score = validate_evaluation(&input)?;

    let mut transaction = state.db.begin().await.map_err(|error| {
        AppError::Internal(format!("failed to begin evaluation submission: {error}"))
    })?;

    let interview =
        sqlx::query_as::<_, (Uuid, InterviewResponseStatus)>(
            r#"
            SELECT evaluator_id, candidate_response
            FROM interviews
            WHERE id = $1
            FOR UPDATE
            "#,
        )
        .bind(interview_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| AppError::Internal(format!("failed to fetch interview: {error}")))?
        .ok_or_else(|| AppError::NotFound("interview not found".into()))?;

    if interview.0 != evaluator_id {
        return Err(AppError::Forbidden(
            "only the operational assessor assigned to this interview can submit its evaluation"
                .into(),
        ));
    }
    if interview.1 != InterviewResponseStatus::Accepted {
        return Err(AppError::Conflict(
            "the candidate must accept the interview time before an evaluation can be submitted"
                .into(),
        ));
    }

    let evaluation = sqlx::query_as::<_, Evaluation>(
        r#"
        INSERT INTO evaluations (
            interview_id, evaluator_id, skill_assessed, score, max_score,
            observations, reasoning, overall_assessment
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, interview_id, evaluator_id, skill_assessed, score, max_score,
                  observations, reasoning, overall_assessment, created_at, updated_at
        "#,
    )
    .bind(interview_id)
    .bind(evaluator_id)
    .bind(input.skill_assessed.trim())
    .bind(input.score)
    .bind(max_score)
    .bind(input.observations.trim())
    .bind(input.reasoning.trim())
    .bind(input.overall_assessment.as_deref().map(str::trim))
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            AppError::Conflict("this interview already has an evaluation".into())
        }
        _ => AppError::Internal(format!("failed to save evaluation: {error}")),
    })?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit evaluation submission: {error}"))
    })?;

    Ok((StatusCode::CREATED, Json(evaluation)))
}
pub async fn list_application_evaluations(
    State(state): State<AppState>,
    Extension(account): Extension<Account>,
    Path(application_id): Path<Uuid>,
) -> Result<Json<Vec<Evaluation>>, AppError> {
    if !matches!(account.role, AccountRole::InternalRecruiter) {
        return Err(AppError::Forbidden(
            "only internal recruiters can list application evaluations".into(),
        ));
    }

    let application_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM applications WHERE id = $1)")
            .bind(application_id)
            .fetch_one(&state.db)
            .await
            .map_err(|error| {
                AppError::Internal(format!("failed to check application existence: {error}"))
            })?;
    if !application_exists {
        return Err(AppError::NotFound("application not found".into()));
    }

    let evaluations = sqlx::query_as::<_, Evaluation>(
        r#"
        SELECT e.id, e.interview_id, e.evaluator_id, e.skill_assessed,
               e.score, e.max_score, e.observations, e.reasoning,
               e.overall_assessment, e.created_at, e.updated_at
        FROM evaluations e
        INNER JOIN interviews i ON i.id = e.interview_id
        WHERE i.application_id = $1
        ORDER BY e.created_at ASC, e.id ASC
        "#,
    )
    .bind(application_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to list application evaluations: {error}"))
    })?;

    Ok(Json(evaluations))
}
