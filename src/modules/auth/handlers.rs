use axum::extract::State;
use axum::Json;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::modules::auth::jwt::create_access_token;
use crate::modules::auth::schemas::{LoginRequest, LoginResponse};
use crate::state::AppState;

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let account = sqlx::query_as::<_, Account>(
        r#"
        SELECT id, name, email, password, role, created_at, updated_at
        FROM accounts
        WHERE email = $1
        "#,
    )
    .bind(&payload.email)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch account: {e}")))?
    .ok_or_else(|| AppError::Unauthorized("invalid email or password".into()))?;

    let password_valid = bcrypt::verify(&payload.password, &account.password)
        .map_err(|e| AppError::Internal(format!("failed to verify password: {e}")))?;

    if !password_valid {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    }

    if account.role != payload.role {
        return Err(AppError::Unauthorized(
            "account role does not match requested role".into(),
        ));
    }

    let access_token = create_access_token(account.id, account.role, &state.jwt_secret)?;

    Ok(Json(LoginResponse {
        id: account.id,
        name: account.name,
        role: account.role,
        access_token,
    }))
}
