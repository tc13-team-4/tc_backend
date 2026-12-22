use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::app_error::AppError;
use crate::middleware::authorizations::authorize_role;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;

async fn require_role(
    request: Request,
    next: Next,
    role: AccountRole,
    message: &'static str,
) -> Result<Response, AppError> {
    let claims = request
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;
    authorize_role(claims, &[role], message)?;
    Ok(next.run(request).await)
}

pub async fn require_hiring_manager(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    require_role(
        request,
        next,
        AccountRole::HiringManager,
        "only hiring managers can submit the manager final decision",
    )
    .await
}

pub async fn require_hr_director(request: Request, next: Next) -> Result<Response, AppError> {
    require_role(
        request,
        next,
        AccountRole::HrDirector,
        "only HR Directors can submit the HR final decision",
    )
    .await
}