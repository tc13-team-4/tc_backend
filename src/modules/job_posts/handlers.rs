use axum::extract::{Extension, Path, State};
use axum::http::StatusCode;
use axum::Json;
use sqlx::types::Json as SqlxJson;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::middleware::authorizations::authorize_role;
use crate::models::accounts::AccountRole;
use crate::models::job_posts::{JobPost, SearchMethod, SearchMethodsStatus};
use crate::models::manager_requests::{ManagerRequest, RequestStatus};
use crate::modules::auth::jwt::Claims;
use crate::modules::job_posts::schemas::{
    CreateJobPostInput, SearchMethodsDecisionInput, UpdateJobPostInput, UpdateSearchMethodsInput,
};
use crate::state::AppState;

pub async fn list_job_posts(State(state): State<AppState>) -> Result<Json<Vec<JobPost>>, AppError> {
    let posts = sqlx::query_as::<_, JobPost>(
        r#"
        SELECT id, manager_request_id, recruiter_id, title, description,
               location, qualifications, terms_of_employment, search_methods,
               search_methods_status, search_methods_approved_by,
               search_methods_approved_at, version, is_active, created_at, updated_at
        FROM job_posts
        ORDER BY created_at DESC, id
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|error| AppError::Internal(format!("failed to fetch job posts: {error}")))?;

    Ok(Json(posts))
}

fn recruiter_id(claims: &Claims) -> Result<Uuid, AppError> {
    authorize_role(
        claims,
        &[AccountRole::InternalRecruiter],
        "only internal recruiters can manage job posts",
    )?;

    Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized("invalid token subject".into()))
}

fn validate_text(value: &str, field: &str) -> Result<(), AppError> {
    if value.trim().is_empty() {
        return Err(AppError::BadRequest(format!("{field} must not be empty")));
    }
    Ok(())
}

fn validate_search_methods(methods: &[SearchMethod]) -> Result<(), AppError> {
    if methods.is_empty() || methods.iter().any(|method| method.method_type.trim().is_empty()) {
        return Err(AppError::BadRequest(
            "at least one search method with a non-empty type is required".into(),
        ));
    }
    Ok(())
}

async fn insert_search_method_types(
    transaction: &mut Transaction<'_, Postgres>,
    methods: &[SearchMethod],
) -> Result<(), AppError> {
    let codes = methods
        .iter()
        .map(|method| method.method_type.clone())
        .collect::<Vec<_>>();
    sqlx::query(
        r#"
        INSERT INTO search_strategy_types (code, label)
        SELECT DISTINCT code, initcap(replace(code, '_', ' '))
        FROM unnest($1::text[]) AS strategy_types(code)
        WHERE true
        ON CONFLICT (code) DO NOTHING
        "#,
    )
    .bind(codes)
    .execute(&mut **transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to save search strategy types: {error}"))
    })?;

    Ok(())
}

pub async fn create_job_post(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(input): Json<CreateJobPostInput>,
) -> Result<(StatusCode, Json<JobPost>), AppError> {
    let recruiter_id = recruiter_id(&claims)?;
    validate_text(&input.location, "location")?;

    let manager_request = sqlx::query_as::<_, ManagerRequest>(
        r#"
        SELECT id, manager_id, job_title, job_responsibility, required_skills,
               number_of_positions, additional_info, status, returned_reason,
               created_at, updated_at
        FROM manager_requests
        WHERE id = $1
        "#,
    )
    .bind(input.manager_request_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to fetch manager request for job post: {error}"))
    })?
    .ok_or_else(|| AppError::NotFound("manager request not found".into()))?;

    if manager_request.status != RequestStatus::Approved {
        return Err(AppError::Conflict(
            "job posts can only be created from approved manager requests".into(),
        ));
    }

    let qualifications = manager_request.required_skills.join("\n");
    let mut transaction = state.db.begin().await.map_err(|error| {
        AppError::Internal(format!("failed to begin job post creation: {error}"))
    })?;

    let post = sqlx::query_as::<_, JobPost>(
        r#"
        INSERT INTO job_posts (
            manager_request_id, recruiter_id, title, description,
            location, qualifications, terms_of_employment
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, manager_request_id, recruiter_id, title, description,
                  location, qualifications, terms_of_employment, search_methods,
                  search_methods_status, search_methods_approved_by,
                  search_methods_approved_at, version, is_active, created_at, updated_at
        "#,
    )
    .bind(manager_request.id)
    .bind(recruiter_id)
    .bind(manager_request.job_title)
    .bind(manager_request.job_responsibility)
    .bind(input.location.trim())
    .bind(qualifications)
    .bind(input.terms_of_employment)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            AppError::Conflict("a job post already exists for this manager request".into())
        }
        _ => AppError::Internal(format!("failed to create job post: {error}")),
    })?;

    sqlx::query(
        r#"
        INSERT INTO evaluation_rounds (job_post_id, job_post_version, status)
        VALUES ($1, $2, 'planning')
        "#,
    )
    .bind(post.id)
    .bind(post.version)
    .execute(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to create evaluation round: {error}")))?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit job post creation: {error}"))
    })?;

    Ok((StatusCode::CREATED, Json(post)))
}

pub async fn update_job_post(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(job_post_id): Path<Uuid>,
    Json(input): Json<UpdateJobPostInput>,
) -> Result<Json<JobPost>, AppError> {
    let _recruiter_id = recruiter_id(&claims)?;
    validate_text(&input.title, "title")?;
    validate_text(&input.description, "description")?;
    validate_text(&input.location, "location")?;
    validate_text(&input.qualifications, "qualifications")?;

    let post = sqlx::query_as::<_, JobPost>(
        r#"
        UPDATE job_posts
        SET title = $2,
            description = $3,
            location = $4,
            qualifications = $5,
            terms_of_employment = $6,
            version = version + 1,
            updated_at = now()
        WHERE id = $1
        RETURNING id, manager_request_id, recruiter_id, title, description,
                  location, qualifications, terms_of_employment, search_methods,
                  search_methods_status, search_methods_approved_by,
                  search_methods_approved_at, version, is_active, created_at, updated_at
        "#,
    )
    .bind(job_post_id)
    .bind(input.title.trim())
    .bind(input.description.trim())
    .bind(input.location.trim())
    .bind(input.qualifications.trim())
    .bind(input.terms_of_employment)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| AppError::Internal(format!("failed to update job post: {error}")))?
    .ok_or_else(|| AppError::NotFound("job post not found".into()))?;

    Ok(Json(post))
}

pub async fn update_job_post_search_methods(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(job_post_id): Path<Uuid>,
    Json(input): Json<UpdateSearchMethodsInput>,
) -> Result<Json<JobPost>, AppError> {
    let _recruiter_id = recruiter_id(&claims)?;
    validate_search_methods(&input.methods)?;
    let mut transaction = state.db.begin().await.map_err(|error| {
        AppError::Internal(format!("failed to begin search method update: {error}"))
    })?;
    insert_search_method_types(&mut transaction, &input.methods).await?;

    let post = sqlx::query_as::<_, JobPost>(
        r#"
        UPDATE job_posts
        SET search_methods = $2,
            search_methods_status = 'pending_approval',
            search_methods_approved_by = NULL,
            search_methods_approved_at = NULL,
            version = version + 1,
            updated_at = now()
        WHERE id = $1
        RETURNING id, manager_request_id, recruiter_id, title, description,
                  location, qualifications, terms_of_employment, search_methods,
                  search_methods_status, search_methods_approved_by,
                  search_methods_approved_at, version, is_active, created_at, updated_at
        "#,
    )
    .bind(job_post_id)
    .bind(SqlxJson(input.methods))
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to update job post search methods: {error}"))
    })?
    .ok_or_else(|| AppError::NotFound("job post not found".into()))?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit search method update: {error}"))
    })?;

    Ok(Json(post))
}

pub async fn approve_job_post_search_methods(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(job_post_id): Path<Uuid>,
    Json(input): Json<SearchMethodsDecisionInput>,
) -> Result<Json<JobPost>, AppError> {
    apply_search_methods_decision(&state, &claims, job_post_id, true, input.note).await
}

pub async fn reject_job_post_search_methods(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(job_post_id): Path<Uuid>,
    Json(input): Json<SearchMethodsDecisionInput>,
) -> Result<Json<JobPost>, AppError> {
    apply_search_methods_decision(&state, &claims, job_post_id, false, input.note).await
}

async fn apply_search_methods_decision(
    state: &AppState,
    claims: &Claims,
    job_post_id: Uuid,
    approve: bool,
    note: Option<String>,
) -> Result<Json<JobPost>, AppError> {
    authorize_role(
        claims,
        &[AccountRole::HrDirector],
        "only HR Directors can review search methods",
    )?;

    let hr_director_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;

    let (status, stage) = if approve {
        (SearchMethodsStatus::Approved, "search_methods_approved")
    } else {
        (SearchMethodsStatus::Rejected, "search_methods_rejected")
    };

    let mut transaction = state
        .db
        .begin()
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to begin search method decision: {error}"))
        })?;

    let post = sqlx::query_as::<_, JobPost>(
        r#"
        UPDATE job_posts
        SET search_methods_status = $2,
            search_methods_approved_by = CASE WHEN $3 THEN $4 ELSE NULL END,
            search_methods_approved_at = CASE WHEN $3 THEN now() ELSE NULL END,
            updated_at = now()
        WHERE id = $1 AND search_methods_status = 'pending_approval'
          AND jsonb_array_length(search_methods) > 0
        RETURNING id, manager_request_id, recruiter_id, title, description,
                  location, qualifications, terms_of_employment, search_methods,
                  search_methods_status, search_methods_approved_by,
                  search_methods_approved_at, version, is_active, created_at, updated_at
        "#,
    )
    .bind(job_post_id)
    .bind(status)
    .bind(approve)
    .bind(hr_director_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to update search methods status: {error}"))
    })?;

    let Some(post) = post else {
        let exists =
            sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM job_posts WHERE id = $1)")
                .bind(job_post_id)
                .fetch_one(&mut *transaction)
                .await
                .map_err(|error| {
                    AppError::Internal(format!("failed to check job post existence: {error}"))
                })?;

        if exists {
            return Err(AppError::Conflict(
                "only pending search methods can be reviewed".into(),
            ));
        }
        return Err(AppError::NotFound("job post not found".into()));
    };

    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('job_post', $1, $2, $3, $4)
        "#,
    )
    .bind(job_post_id)
    .bind(stage)
    .bind(hr_director_id)
    .bind(note)
    .execute(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to record search methods decision: {error}"))
    })?;

    transaction
        .commit()
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to commit search methods decision: {error}"))
        })?;

    Ok(Json(post))
}

#[cfg(test)]
mod tests {
    use super::validate_search_methods;
    use crate::models::job_posts::SearchMethod;

    #[test]
    fn search_methods_require_at_least_one_method() {
        assert!(validate_search_methods(&[]).is_err());
    }

    #[test]
    fn search_methods_require_a_non_empty_type() {
        let methods = [SearchMethod {
            method_type: "  ".into(),
            provider: None,
            url: None,
            description: None,
        }];

        assert!(validate_search_methods(&methods).is_err());
    }
}