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
            "only internal recruiters can manage job posts".into(),
        ));
    }

    Ok(next.run(request).await)
}

pub async fn require_hr_director(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let role = request
        .extensions()
        .get::<Claims>()
        .map(|claims| claims.role)
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    if role != AccountRole::HrDirector {
        return Err(AppError::Forbidden(
            "only HR Directors can review search methods".into(),
        ));
    }

    Ok(next.run(request).await)
}