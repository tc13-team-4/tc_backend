use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::errors::app_error::AppError;

pub async fn application_evaluations_complete(
    transaction: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<bool, AppError> {
    sqlx::query_scalar::<_, bool>(
        r#"
        SELECT
            EXISTS (
                SELECT 1
                FROM interviews i
                JOIN evaluations e ON e.interview_id = i.id
                WHERE i.application_id = $1
            )
            AND NOT EXISTS (
                SELECT 1
                FROM interviews i
                LEFT JOIN evaluations e ON e.interview_id = i.id
                WHERE i.application_id = $1
                  AND (
                      i.candidate_response = 'pending'
                      OR (i.candidate_response = 'accepted' AND e.id IS NULL)
                  )
            )
        "#,
    )
    .bind(application_id)
    .fetch_one(&mut **transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to check application evaluations: {error}"))
    })
}
