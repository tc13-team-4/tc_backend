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
    require_role(&request, AccountRole::HiringManager, "hiring managers")?;
    Ok(next.run(request).await)
}

pub async fn require_hr_director(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    require_role(&request, AccountRole::HrDirector, "HR Directors")?;
    Ok(next.run(request).await)
}

fn require_role(
    request: &Request,
    required_role: AccountRole,
    role_name: &str,
) -> Result<(), AppError> {
    let role = request
        .extensions()
        .get::<Claims>()
        .map(|claims| claims.role)
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    if role != required_role {
        return Err(AppError::Forbidden(
            format!("only {role_name} can perform this action"),
        ));
    }

    Ok(())
}