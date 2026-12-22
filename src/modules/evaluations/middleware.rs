use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::app_error::AppError;
use crate::middleware::authorizations::authorize_role;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;

pub async fn require_operational_assessor(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let claims = request
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    authorize_role(
        claims,
        &[AccountRole::OperationalAssessor],
        "only operational assessors can submit evaluations",
    )?;

    Ok(next.run(request).await)
}