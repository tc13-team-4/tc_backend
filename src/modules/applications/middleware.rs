use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;

pub async fn require_internal_recruiter(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let role = request
        .extensions()
        .get::<Claims>()
        .map(|claims| claims.role)
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    if role != AccountRole::InternalRecruiter {
        return Err(AppError::Forbidden(
            "only internal recruiters can record applications".into(),
        ));
    }

    Ok(next.run(request).await)
}

pub async fn require_application_reader(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let role = request
        .extensions()
        .get::<Claims>()
        .map(|claims| claims.role)
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    if !matches!(
        role,
        AccountRole::InternalRecruiter | AccountRole::HiringManager
    ) {
        return Err(AppError::Forbidden(
            "only internal recruiters or hiring managers can list applications".into(),
        ));
    }

    Ok(next.run(request).await)
}