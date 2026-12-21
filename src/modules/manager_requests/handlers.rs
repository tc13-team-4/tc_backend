use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::models::manager_requests::{ManagerRequest, RequestStatus};
use crate::modules::auth::jwt::Claims;
use crate::modules::manager_requests::schemas::ManagerRequestInput;
use crate::state::AppState;

fn hiring_manager_id(claims: &Claims) -> Result<Uuid, AppError> {
    if claims.role != AccountRole::HiringManager {
        return Err(AppError::Forbidden(
            "only hiring managers can manage their requests".into(),
        ));
    }

    Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))
}

fn validate_request(input: &ManagerRequestInput) -> Result<(), AppError> {
    if input.number_of_positions <= 0 {
        return Err(AppError::BadRequest(
            "number_of_positions must be greater than zero".into(),
        ));
    }
    Ok(())
}

pub async fn create_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(input): Json<ManagerRequestInput>,
) -> Result<(StatusCode, Json<ManagerRequest>), AppError> {
    let manager_id = hiring_manager_id(&claims)?;
    validate_request(&input)?;

    let request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        INSERT INTO manager_requests (
            manager_id, job_title, job_responsibility, required_skills,
            number_of_positions, additional_info, status
        )
        VALUES ($1, $2, $3, $4, $5, $6, 'pending')
        RETURNING id, manager_id, job_title, job_responsibility, required_skills,
                  number_of_positions, additional_info, status, returned_reason,
                  created_at, updated_at
        "#,
    )
    .bind(manager_id)
    .bind(&input.job_title)
    .bind(&input.job_responsibility)
    .bind(&input.required_skills)
    .bind(input.number_of_positions)
    .bind(&input.additional_info)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to create manager request: {e}")))?;

    Ok((StatusCode::CREATED, Json(request)))
}

pub async fn update_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
    Json(input): Json<ManagerRequestInput>,
) -> Result<Json<ManagerRequest>, AppError> {
    let manager_id = hiring_manager_id(&claims)?;
    validate_request(&input)?;

    let request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        UPDATE manager_requests
        SET job_title = $3,
            job_responsibility = $4,
            required_skills = $5,
            number_of_positions = $6,
            additional_info = $7,
            status = 'pending',
            returned_reason = NULL,
            updated_at = now()
        WHERE id = $1 AND manager_id = $2
          AND status IN ('pending', 'returned_for_clarification')
        RETURNING id, manager_id, job_title, job_responsibility, required_skills,
                  number_of_positions, additional_info, status, returned_reason,
                  created_at, updated_at
        "#,
    )
    .bind(request_id)
    .bind(manager_id)
    .bind(&input.job_title)
    .bind(&input.job_responsibility)
    .bind(&input.required_skills)
    .bind(input.number_of_positions)
    .bind(&input.additional_info)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to update manager request: {e}")))?;

    match request {
        Some(request) => Ok(Json(request)),
        None => Err(request_change_conflict(&state, request_id, manager_id).await),
    }
}

pub async fn delete_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let manager_id = hiring_manager_id(&claims)?;

    let result = sqlx::query(
        r#"
        DELETE FROM manager_requests
        WHERE id = $1 AND manager_id = $2
          AND status IN ('pending', 'returned_for_clarification')
        "#,
    )
    .bind(request_id)
    .bind(manager_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to delete manager request: {e}")))?;

    if result.rows_affected() == 1 {
        return Ok(StatusCode::NO_CONTENT);
    }

    Err(request_change_conflict(&state, request_id, manager_id).await)
}

async fn request_change_conflict(
    state: &AppState,
    request_id: Uuid,
    manager_id: Uuid,
) -> AppError {
    let request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        SELECT id, manager_id, job_title, job_responsibility, required_skills,
               number_of_positions, additional_info, status, returned_reason,
               created_at, updated_at
        FROM manager_requests
        WHERE id = $1 AND manager_id = $2
        "#,
    )
    .bind(request_id)
    .bind(manager_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch manager request: {e}")));

    let request = match request {
        Ok(Some(request)) => request,
        Ok(None) => return AppError::NotFound("manager request not found".into()),
        Err(error) => return error,
    };

    if matches!(
        request.status,
        RequestStatus::Pending | RequestStatus::ReturnedForClarification
    ) {
        return AppError::Conflict("manager request could not be changed; please retry".into());
    }

    AppError::Conflict("only pending or returned requests can be changed".into())
}