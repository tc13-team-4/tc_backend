use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::middleware::authorizations::authorize_role;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;
use crate::modules::users::schemas::UserResponse;
use crate::state::AppState;

pub async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    let users = sqlx::query_as::<_, UserResponse>(
        r#"
        SELECT id, name, email, role, created_at, updated_at
        FROM accounts
        ORDER BY created_at, id
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch users: {e}")))?;

    Ok(Json(users))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(user_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let requester_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;
    if requester_id != user_id {
        authorize_role(
            &claims,
            &[AccountRole::HrDirector],
            "you can only delete your own account",
        )?;
    }

    let result = sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(db_error) if db_error.is_foreign_key_violation() => {
                AppError::Conflict("user cannot be deleted because related records exist".into())
            }
            _ => AppError::Internal(format!("failed to delete user: {error}")),
        })?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("user not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}
