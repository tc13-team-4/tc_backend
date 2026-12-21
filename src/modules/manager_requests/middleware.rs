use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;

pub async fn require_hiring_manager(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let role = request
        .extensions()
        .get::<Claims>()
        .map(|claims| claims.role)
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    if role != AccountRole::HiringManager {
        return Err(AppError::Forbidden(
            "only hiring managers can manage their requests".into(),
        ));
    }

    Ok(next.run(request).await)
}