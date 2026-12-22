use sqlx::{types::Json, PgPool};
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::{Account, AccountRole};
use crate::models::evaluation_summaries::{EvaluationSummary, EvaluationSummaryStatus};
use crate::modules::evaluation_summaries::schemas::CreateEvaluationSummaryInput;
use crate::modules::evaluations::service::application_evaluations_complete;

fn validate_summary(raw: &str) -> Result<String, AppError> {
    let summary = raw.trim();
    if summary.is_empty() {
        return Err(AppError::BadRequest("summary cannot be empty".into()));
    }
    Ok(summary.to_owned())
}

pub async fn create_evaluation_summary(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
    input: CreateEvaluationSummaryInput,
) -> Result<EvaluationSummary, AppError> {
    if account.role != AccountRole::InternalRecruiter {
        return Err(AppError::Forbidden(
            "only internal recruiters can create evaluation summaries".into(),
        ));
    }
    let summary = validate_summary(&input.summary)?;

    let mut transaction = db.begin().await.map_err(|error| {
        AppError::Internal(format!("failed to begin evaluation summary: {error}"))
    })?;

    let application =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM applications WHERE id = $1 FOR UPDATE")
            .bind(application_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| {
                AppError::Internal(format!("failed to load summary application: {error}"))
            })?
            .ok_or_else(|| AppError::NotFound("application not found".into()))?;

    let has_evaluations = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
            SELECT 1
            FROM interviews i
            JOIN evaluations e ON e.interview_id = i.id
            WHERE i.application_id = $1
        )
        "#,
    )
    .bind(application)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to check application evaluations: {error}"))
    })?;
    if !has_evaluations {
        return Err(AppError::Conflict(
            "an evaluation summary requires at least one interview evaluation".into(),
        ));
    }

    if input.status == EvaluationSummaryStatus::SubmittedToHr
        && !application_evaluations_complete(&mut transaction, application).await?
    {
        return Err(AppError::Conflict(
            "all interview evaluations must be complete before submitting the summary to HR".into(),
        ));
    }

    let evaluation_summary = sqlx::query_as::<_, EvaluationSummary>(
        r#"
        INSERT INTO evaluation_summaries (
            application_id, recruiter_id, summary, criteria_comparison,
            status, submitted_to_hr_at
        )
        VALUES (
            $1, $2, $3, $4, $5,
            CASE WHEN $5 = 'submitted_to_hr'::summary_status THEN now() END
        )
        RETURNING id, application_id, recruiter_id, summary, criteria_comparison,
                  status, submitted_to_hr_at, created_at, updated_at
        "#,
    )
    .bind(application)
    .bind(account.id)
    .bind(summary)
    .bind(Json(input.criteria_comparison))
    .bind(input.status)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            AppError::Conflict("an evaluation summary already exists for this application".into())
        }
        _ => AppError::Internal(format!("failed to create evaluation summary: {error}")),
    })?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit evaluation summary: {error}"))
    })?;

    Ok(evaluation_summary)
}

pub async fn get_evaluation_summary(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
) -> Result<EvaluationSummary, AppError> {
    if !matches!(
        account.role,
        AccountRole::HiringManager | AccountRole::HrDirector
    ) {
        return Err(AppError::Forbidden(
            "only hiring managers and HR Directors can read evaluation summaries".into(),
        ));
    }

    let manager_id = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT mr.manager_id
        FROM applications a
        INNER JOIN job_posts jp ON jp.id = a.job_post_id
        INNER JOIN manager_requests mr ON mr.id = jp.manager_request_id
        WHERE a.id = $1
        "#,
    )
    .bind(application_id)
    .fetch_optional(db)
    .await
    .map_err(|error| AppError::Internal(format!("failed to load summary application: {error}")))?
    .ok_or_else(|| AppError::NotFound("application not found".into()))?;

    if account.role == AccountRole::HiringManager && manager_id != account.id {
        return Err(AppError::Forbidden(
            "hiring managers can only read summaries for their own applications".into(),
        ));
    }

    sqlx::query_as::<_, EvaluationSummary>(
        r#"
        SELECT id, application_id, recruiter_id, summary, criteria_comparison,
               status, submitted_to_hr_at, created_at, updated_at
        FROM evaluation_summaries
        WHERE application_id = $1
          AND status = 'submitted_to_hr'
        "#,
    )
    .bind(application_id)
    .fetch_optional(db)
    .await
    .map_err(|error| AppError::Internal(format!("failed to fetch evaluation summary: {error}")))?
    .ok_or_else(|| AppError::NotFound("submitted evaluation summary not found".into()))
}
