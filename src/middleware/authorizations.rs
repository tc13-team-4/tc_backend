use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::app_error::AppError;
use crate::models::accounts::AccountRole;
use crate::modules::auth::jwt::Claims;

pub fn authorize_role(
    claims: &Claims,
    allowed_roles: &[AccountRole],
    forbidden_message: &str,
) -> Result<(), AppError> {
    if allowed_roles.contains(&claims.role) {
        Ok(())
    } else {
        Err(AppError::Forbidden(forbidden_message.into()))
    }
}

fn authorize_request(
    request: &Request,
    allowed_roles: &[AccountRole],
    forbidden_message: &str,
) -> Result<(), AppError> {
    let claims = request
        .extensions()
        .get::<Claims>()
        .ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;

    authorize_role(claims, allowed_roles, forbidden_message)
}

async fn continue_if_authorized(
    request: Request,
    next: Next,
    allowed_roles: &[AccountRole],
    forbidden_message: &str,
) -> Result<Response, AppError> {
    authorize_request(&request, allowed_roles, forbidden_message)?;
    Ok(next.run(request).await)
}

pub async fn require_internal_recruiter_for_applications(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::InternalRecruiter],
        "only internal recruiters can record applications",
    )
    .await
}

pub async fn require_application_reader(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::InternalRecruiter, AccountRole::HiringManager],
        "only internal recruiters or hiring managers can list applications",
    )
    .await
}

pub async fn require_hiring_manager_for_application_decision(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::HiringManager],
        "only the hiring manager for the job post can decide this application",
    )
    .await
}

pub async fn require_hr_director_for_advanced_applications(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::HrDirector],
        "only HR Directors can list advanced applications",
    )
    .await
}

pub async fn require_internal_recruiter_for_job_posts(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::InternalRecruiter],
        "only internal recruiters can manage job posts",
    )
    .await
}

pub async fn require_hr_director_for_job_posts(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::HrDirector],
        "only HR Directors can review search methods",
    )
    .await
}

pub async fn require_hiring_manager_for_manager_requests(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::HiringManager],
        "only hiring managers can perform this action",
    )
    .await
}

pub async fn require_hr_director_for_manager_requests(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::HrDirector],
        "only HR Directors can perform this action",
    )
    .await
}

pub async fn require_internal_recruiter_for_interviews(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::InternalRecruiter],
        "only internal recruiters can schedule interviews",
    )
    .await
}

pub async fn require_candidate_for_interviews(
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    continue_if_authorized(
        request,
        next,
        &[AccountRole::Candidate],
        "only candidates can respond to interviews",
    )
    .await
}
