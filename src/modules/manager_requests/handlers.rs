use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::models::manager_requests::{ManagerRequest, RequestStatus};
use crate::modules::auth::jwt::Claims;
use crate::modules::manager_requests::schemas::{
    DecisionNote, ManagerRequestFilter, ManagerRequestInput, ReturnRequest,
};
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

pub async fn list_manager_requests(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(filter): Query<ManagerRequestFilter>,
) -> Result<Json<Vec<ManagerRequest>>, AppError> {
    let requests = match claims.role {
        AccountRole::HiringManager => {
            let manager_id = Uuid::parse_str(&claims.sub)
                .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;

            sqlx::query_as::<_, ManagerRequest>(
                r#"
                SELECT id, manager_id, job_title, job_responsibility, required_skills,
                       number_of_positions, additional_info, status, returned_reason,
                       created_at, updated_at
                FROM manager_requests
                WHERE manager_id = $1
                  AND ($2::request_status IS NULL OR status = $2)
                ORDER BY created_at DESC
                "#,
            )
            .bind(manager_id)
            .bind(filter.status)
            .fetch_all(&state.db)
            .await
        }
        AccountRole::HrDirector => {
            sqlx::query_as::<_, ManagerRequest>(
                r#"
                SELECT id, manager_id, job_title, job_responsibility, required_skills,
                       number_of_positions, additional_info, status, returned_reason,
                       created_at, updated_at
                FROM manager_requests
                WHERE $1::request_status IS NULL OR status = $1
                ORDER BY created_at DESC
                "#,
            )
            .bind(filter.status)
            .fetch_all(&state.db)
            .await
        }
        _ => {
            return Err(AppError::Forbidden(
                "only hiring managers and HR Directors can list manager requests".into(),
            ));
        }
    }
    .map_err(|e| AppError::Internal(format!("failed to list manager requests: {e}")))?;

    Ok(Json(requests))
}

pub async fn get_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
) -> Result<Json<ManagerRequest>, AppError> {
    let request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        SELECT id, manager_id, job_title, job_responsibility, required_skills,
               number_of_positions, additional_info, status, returned_reason,
               created_at, updated_at
        FROM manager_requests
        WHERE id = $1
        "#,
    )
    .bind(request_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch manager request: {e}")))?;

    let Some(request) = request else {
        return Err(AppError::NotFound("manager request not found".into()));
    };

    match claims.role {
        AccountRole::HrDirector => Ok(Json(request)),
        AccountRole::HiringManager => {
            let manager_id = Uuid::parse_str(&claims.sub)
                .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;
            if request.manager_id == manager_id {
                Ok(Json(request))
            } else {
                Err(AppError::Forbidden(
                    "you can only view your own manager requests".into(),
                ))
            }
        }
        _ => Err(AppError::Forbidden(
            "only hiring managers and HR Directors can view manager requests".into(),
        )),
    }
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

pub async fn approve_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
    Json(input): Json<DecisionNote>,
) -> Result<Json<ManagerRequest>, AppError> {
    let hr_director_id = hr_director_id(&claims)?;
    apply_hr_decision(
        &state,
        request_id,
        hr_director_id,
        RequestStatus::Approved,
        input.note,
    )
    .await
    .map(Json)
}

pub async fn reject_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
    Json(input): Json<DecisionNote>,
) -> Result<Json<ManagerRequest>, AppError> {
    let hr_director_id = hr_director_id(&claims)?;
    apply_hr_decision(
        &state,
        request_id,
        hr_director_id,
        RequestStatus::Rejected,
        input.note,
    )
    .await
    .map(Json)
}

pub async fn return_manager_request(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(request_id): Path<Uuid>,
    Json(input): Json<ReturnRequest>,
) -> Result<Json<ManagerRequest>, AppError> {
    let hr_director_id = hr_director_id(&claims)?;
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(AppError::BadRequest(
            "reason must not be empty".into(),
        ));
    }

    apply_hr_decision(
        &state,
        request_id,
        hr_director_id,
        RequestStatus::ReturnedForClarification,
        Some(reason.to_owned()),
    )
    .await
    .map(Json)
}

fn hr_director_id(claims: &Claims) -> Result<Uuid, AppError> {
    if claims.role != AccountRole::HrDirector {
        return Err(AppError::Forbidden(
            "only HR Directors can review manager requests".into(),
        ));
    }

    Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))
}

async fn apply_hr_decision(
    state: &AppState,
    request_id: Uuid,
    hr_director_id: Uuid,
    status: RequestStatus,
    note: Option<String>,
) -> Result<ManagerRequest, AppError> {
    let stage = match status {
        RequestStatus::Approved => "approved",
        RequestStatus::Rejected => "rejected",
        RequestStatus::ReturnedForClarification => "returned_for_clarification",
        RequestStatus::Pending => {
            return Err(AppError::Internal(
                "pending is not a valid HR decision".into(),
            ));
        }
    };

    let mut transaction = state
        .db
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("failed to begin manager request decision: {e}")))?;

    let request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        UPDATE manager_requests
        SET status = $2,
            returned_reason = $3,
            updated_at = now()
        WHERE id = $1 AND status = 'pending'
        RETURNING id, manager_id, job_title, job_responsibility, required_skills,
                  number_of_positions, additional_info, status, returned_reason,
                  created_at, updated_at
        "#,
    )
    .bind(request_id)
    .bind(status)
    .bind(if status == RequestStatus::ReturnedForClarification {
        note.as_deref()
    } else {
        None
    })
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|e| AppError::Internal(format!("failed to update manager request: {e}")))?;

    let Some(request) = request else {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM manager_requests WHERE id = $1)",
        )
        .bind(request_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|e| AppError::Internal(format!("failed to find manager request: {e}")))?;

        if exists {
            return Err(AppError::Conflict(
                "only pending manager requests can be reviewed".into(),
            ));
        }
        return Err(AppError::NotFound("manager request not found".into()));
    };

    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('manager_request', $1, $2, $3, $4)
        "#,
    )
    .bind(request_id)
    .bind(stage)
    .bind(hr_director_id)
    .bind(note)
    .execute(&mut *transaction)
    .await
    .map_err(|e| AppError::Internal(format!("failed to record manager request decision: {e}")))?;

    transaction
        .commit()
        .await
        .map_err(|e| AppError::Internal(format!("failed to commit manager request decision: {e}")))?;

    Ok(request)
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