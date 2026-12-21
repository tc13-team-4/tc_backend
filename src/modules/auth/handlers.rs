use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::modules::auth::jwt::create_access_token;
use crate::modules::auth::schemas::{
    LoginRequest, LoginResponse, RegisterRequest, RegisterResponse,
};
use crate::state::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<RegisterResponse>), AppError> {
    let password_hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Internal(format!("failed to hash password: {e}")))?;

    let account = sqlx::query_as::<_, Account>(
        r#"
        INSERT INTO accounts (name, email, password, role)
        VALUES ($1, $2, $3, $4)
        RETURNING id, name, email, password, role, created_at, updated_at
        "#,
    )
    .bind(&payload.name)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(payload.role)
    .fetch_one(&state.db)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
            AppError::Conflict("email already registered".into())
        }
        _ => AppError::Internal(format!("failed to create account: {e}")),
    })?;

    let access_token = create_access_token(account.id, account.role, &state.jwt_secret)?;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            id: account.id,
            name: account.name,
            email: account.email,
            role: account.role,
            access_token,
        }),
    ))
}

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
