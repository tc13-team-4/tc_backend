use axum::extract::State;
use axum::Json;

use crate::errors::app_error::AppError;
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
