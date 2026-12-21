use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::accounts::Account;
use crate::modules::auth::jwt::Claims;
use crate::state::AppState;

pub async fn authorize(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let claims = request
        .extensions()
        .get::<Claims>()
        .cloned()
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    let account_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;

    let account = sqlx::query_as::<_, Account>(
        r#"
        SELECT id, name, email, password, role, created_at, updated_at
        FROM accounts
        WHERE id = $1
        "#,
    )
    .bind(account_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch account: {e}")))?
    .ok_or_else(|| AppError::Unauthorized("account not found".into()))?;

    request.extensions_mut().insert(account);
    Ok(next.run(request).await)
}
