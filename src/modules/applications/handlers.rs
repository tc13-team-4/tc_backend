use axum::extract::{Extension, Path, Query, State};
use axum::http::{StatusCode, Uri};
use axum::Json;
use chrono::{DateTime, Utc};
use sqlx::types::Json as SqlxJson;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::middleware::authorizations::authorize_role;
use crate::models::accounts::AccountRole;
use crate::models::application_reviews::ReviewStatus;
use crate::models::applications::{Application, ApplicationDocument};
use crate::models::final_decisions::FinalDecisionStatus;
use crate::modules::applications::schemas::{
    AdvancedApplicationsFilter, ApplicationFilter, ApplicationJourney,
    ApplicationJourneyFinalStatus, ApplicationJourneyStageStatus, ApplicationReviewInput,
    CreateApplicationInput,
};
use crate::modules::auth::jwt::Claims;
use crate::state::AppState;

const APPLICATION_WITH_REVIEW_QUERY: &str = r#"
    SELECT a.id, a.job_post_id, a.job_post_version, a.candidate_id, a.resume_url,
           a.documents, a.submitted_at, a.created_at, a.updated_at, r.id AS review_id,
           r.status AS review_status, r.advancement_documents, r.reviewer_id,
           r.created_at AS review_created_at, r.updated_at AS review_updated_at
    FROM applications a
    JOIN application_reviews r ON r.application_id = a.id
    WHERE a.id = $1
"#;

#[derive(sqlx::FromRow)]
struct ApplicationJourneyRow {
    application_id: Uuid,
    job_post_id: Uuid,
    job_title: String,
    submitted_at: DateTime<Utc>,
    recruiter_review_status: Option<ReviewStatus>,
    hr_director_approved_at: Option<DateTime<Utc>>,
    hr_director_approved: Option<bool>,
    manager_approved_at: Option<DateTime<Utc>>,
    manager_approved: Option<bool>,
    decision_status: Option<FinalDecisionStatus>,
}

fn recruiter_journey_status(status: Option<ReviewStatus>) -> ApplicationJourneyStageStatus {
    match status {
        Some(ReviewStatus::Advanced) => ApplicationJourneyStageStatus::Accepted,
        Some(ReviewStatus::Rejected) => ApplicationJourneyStageStatus::Refused,
        _ => ApplicationJourneyStageStatus::Pending,
    }
}

fn vote_journey_status(
    decided_at: Option<DateTime<Utc>>,
    approved: Option<bool>,
) -> ApplicationJourneyStageStatus {
    match (decided_at, approved) {
        (Some(_), Some(true)) => ApplicationJourneyStageStatus::Accepted,
        (Some(_), Some(false)) => ApplicationJourneyStageStatus::Refused,
        _ => ApplicationJourneyStageStatus::Pending,
    }
}

fn final_journey_status(status: Option<FinalDecisionStatus>) -> ApplicationJourneyFinalStatus {
    match status {
        Some(FinalDecisionStatus::Hired) => ApplicationJourneyFinalStatus::Hired,
        Some(FinalDecisionStatus::Rejected) => ApplicationJourneyFinalStatus::NotHired,
        Some(FinalDecisionStatus::Pending)
        | Some(FinalDecisionStatus::AdditionalEvalRequired)
        | None => ApplicationJourneyFinalStatus::Pending,
    }
}

fn internal_recruiter_id(claims: &Claims) -> Result<Uuid, AppError> {
    authorize_role(
        claims,
        &[AccountRole::InternalRecruiter],
        "only internal recruiters can manage applications",
    )?;

    Uuid::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized("invalid token subject".into()))
}

fn validate_recruiter_review_status(status: ReviewStatus) -> Result<(), AppError> {
    if matches!(
        status,
        ReviewStatus::PendingManager | ReviewStatus::Advanced | ReviewStatus::Rejected
    ) {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "recruiter status must be pending_manager, advanced, or rejected".into(),
        ))
    }
}

fn validate_manager_review_status(status: ReviewStatus) -> Result<(), AppError> {
    if matches!(status, ReviewStatus::Advanced | ReviewStatus::Rejected) {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "manager status must be advanced or rejected".into(),
        ))
    }
}

fn review_stage(status: ReviewStatus) -> &'static str {
    match status {
        ReviewStatus::NotReviewed => "application_not_reviewed",
        ReviewStatus::Reviewed => "application_reviewed",
        ReviewStatus::PendingManager => "application_pending_manager",
        ReviewStatus::Advanced => "application_advanced",
        ReviewStatus::Rejected => "application_rejected",
    }
}

async fn advancement_documents(
    state: &AppState,
    application_id: Uuid,
    advances: bool,
    documents: Option<Vec<String>>,
) -> Result<Option<SqlxJson<Vec<String>>>, AppError> {
    let (resume_url, application_documents) =
        sqlx::query_as::<_, (String, SqlxJson<Vec<ApplicationDocument>>)>(
            "SELECT resume_url, documents FROM applications WHERE id = $1",
        )
        .bind(application_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|error| {
            AppError::Internal(format!(
                "failed to fetch application documents for review: {error}"
            ))
        })?
        .ok_or_else(|| AppError::NotFound("application not found".into()))?;

    if !advances {
        if documents.is_some() {
            return Err(AppError::BadRequest(
                "advancement_documents can only be provided when status is advanced".into(),
            ));
        }
        return Ok(None);
    }

    let Some(documents) = documents else {
        return Ok(None);
    };

    let available_documents = application_documents
        .0
        .iter()
        .map(|document| document.url.clone())
        .chain(std::iter::once(resume_url))
        .collect::<std::collections::HashSet<_>>();
    let documents = documents
        .into_iter()
        .map(|document| document.trim().to_string())
        .collect::<Vec<_>>();

    if documents
        .iter()
        .any(|document| document.is_empty() || !available_documents.contains(document))
    {
        return Err(AppError::BadRequest(
            "advancement_documents must contain links already attached to the application".into(),
        ));
    }

    Ok(Some(SqlxJson(documents)))
}

fn validate_http_url(url: &str, field: &str) -> Result<(), AppError> {
    let url = url.trim();
    let uri = url.parse::<Uri>().ok();
    let valid = uri
        .as_ref()
        .and_then(|uri| uri.scheme_str())
        .is_some_and(|scheme| scheme == "http" || scheme == "https")
        && uri.as_ref().and_then(|uri| uri.host()).is_some();

    if !valid {
        return Err(AppError::BadRequest(format!(
            "{field} must be a valid HTTP or HTTPS URL"
        )));
    }
    Ok(())
}

pub async fn create_application(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(input): Json<CreateApplicationInput>,
) -> Result<(StatusCode, Json<Application>), AppError> {
    internal_recruiter_id(&claims)?;

    validate_http_url(&input.resume_url, "resume_url")?;
    for document in &input.documents {
        if document.name.trim().is_empty() {
            return Err(AppError::BadRequest(
                "document name must not be empty".into(),
            ));
        }
        validate_http_url(&document.url, "document url")?;
    }

    let candidate_role =
        sqlx::query_scalar::<_, AccountRole>("SELECT role FROM accounts WHERE id = $1")
            .bind(input.candidate_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|error| AppError::Internal(format!("failed to fetch candidate: {error}")))?
            .ok_or_else(|| AppError::NotFound("candidate not found".into()))?;

    if candidate_role != AccountRole::Candidate {
        return Err(AppError::BadRequest(
            "candidate_id must reference a candidate account".into(),
        ));
    }

    let job_post_version =
        sqlx::query_scalar::<_, i32>("SELECT version FROM job_posts WHERE id = $1")
            .bind(input.job_post_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|error| AppError::Internal(format!("failed to fetch job post: {error}")))?
            .ok_or_else(|| AppError::NotFound("job post not found".into()))?;

    let uploaded_at = chrono::Utc::now();
    let documents = input
        .documents
        .iter()
        .map(|document| ApplicationDocument {
            name: document.name.trim().to_string(),
            url: document.url.trim().to_string(),
            uploaded_at,
        })
        .collect::<Vec<_>>();

    let application = sqlx::query_as::<_, Application>(
        r#"
        INSERT INTO applications (
            job_post_id, job_post_version, candidate_id, resume_url, documents
        )
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, job_post_id, job_post_version, candidate_id, resume_url,
                  documents, submitted_at, created_at, updated_at,
                  'not_reviewed'::review_status AS review_status,
                  NULL::jsonb AS advancement_documents,
                  NULL::uuid AS review_id,
                  NULL::uuid AS reviewer_id,
                  NULL::timestamptz AS review_created_at,
                  NULL::timestamptz AS review_updated_at
        "#,
    )
    .bind(input.job_post_id)
    .bind(job_post_version)
    .bind(input.candidate_id)
    .bind(input.resume_url.trim())
    .bind(SqlxJson(documents))
    .fetch_one(&state.db)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            AppError::Conflict(
                "this candidate already has an application for this job-post version".into(),
            )
        }
        _ => AppError::Internal(format!("failed to create application: {error}")),
    })?;

    Ok((StatusCode::CREATED, Json(application)))
}

pub async fn list_applications(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(filter): Query<ApplicationFilter>,
) -> Result<Json<Vec<Application>>, AppError> {
    authorize_role(
        &claims,
        &[AccountRole::InternalRecruiter, AccountRole::HiringManager],
        "only internal recruiters or hiring managers can list applications",
    )?;

    let job_post_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM job_posts WHERE id = $1)")
            .bind(filter.job_post_id)
            .fetch_one(&state.db)
            .await
            .map_err(|error| AppError::Internal(format!("failed to check job post: {error}")))?;

    if !job_post_exists {
        return Err(AppError::NotFound("job post not found".into()));
    }

    if claims.role == AccountRole::HiringManager {
        let manager_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;
        let owns_job_post = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM job_posts p
                JOIN manager_requests m ON m.id = p.manager_request_id
                WHERE p.id = $1 AND m.manager_id = $2
            )
            "#,
        )
        .bind(filter.job_post_id)
        .bind(manager_id)
        .fetch_one(&state.db)
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to verify manager job-post access: {error}"))
        })?;

        if !owns_job_post {
            return Err(AppError::Forbidden(
                "hiring managers can only list applications for their own job posts".into(),
            ));
        }
    }

    let applications = sqlx::query_as::<_, Application>(
        r#"
        SELECT a.id, a.job_post_id, a.job_post_version, a.candidate_id, a.resume_url,
               a.documents, a.submitted_at, a.created_at, a.updated_at,
               COALESCE(r.status, 'not_reviewed'::review_status) AS review_status,
               r.advancement_documents, r.id AS review_id, r.reviewer_id,
               r.created_at AS review_created_at, r.updated_at AS review_updated_at
        FROM applications a
        LEFT JOIN application_reviews r ON r.application_id = a.id
        WHERE a.job_post_id = $1
        ORDER BY a.submitted_at, a.id
        "#,
    )
    .bind(filter.job_post_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| AppError::Internal(format!("failed to list applications: {error}")))?;

    Ok(Json(applications))
}

pub async fn list_application_journeys(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<ApplicationJourney>>, AppError> {
    authorize_role(
        &claims,
        &[AccountRole::Candidate],
        "only candidates can view their application journeys",
    )?;
    let candidate_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;

    let applications = sqlx::query_as::<_, ApplicationJourneyRow>(
        r#"
        SELECT a.id AS application_id, a.job_post_id, jp.title AS job_title,
               a.submitted_at, ar.status AS recruiter_review_status,
               fd.hr_director_approved_at, fd.hr_director_approved,
               fd.manager_approved_at, fd.manager_approved,
               fd.final_status AS decision_status
        FROM applications a
        INNER JOIN job_posts jp ON jp.id = a.job_post_id
        LEFT JOIN application_reviews ar ON ar.application_id = a.id
        LEFT JOIN final_decisions fd ON fd.application_id = a.id
        WHERE a.candidate_id = $1
        ORDER BY a.submitted_at DESC, a.id
        "#,
    )
    .bind(candidate_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        AppError::Internal(format!(
            "failed to fetch candidate application journeys: {error}"
        ))
    })?;

    let journeys = applications
        .into_iter()
        .map(|application| ApplicationJourney {
            application_id: application.application_id,
            job_post_id: application.job_post_id,
            job_title: application.job_title,
            submitted_at: application.submitted_at,
            recruiter_status: recruiter_journey_status(application.recruiter_review_status),
            hr_status: vote_journey_status(
                application.hr_director_approved_at,
                application.hr_director_approved,
            ),
            manager_status: vote_journey_status(
                application.manager_approved_at,
                application.manager_approved,
            ),
            final_status: final_journey_status(application.decision_status),
        })
        .collect();

    Ok(Json(journeys))
}

pub async fn list_advanced_applications(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(filter): Query<AdvancedApplicationsFilter>,
) -> Result<Json<Vec<Application>>, AppError> {
    authorize_role(
        &claims,
        &[AccountRole::HrDirector],
        "only HR Directors can list advanced applications",
    )?;

    let applications = sqlx::query_as::<_, Application>(
        r#"
        SELECT a.id, a.job_post_id, a.job_post_version, a.candidate_id, a.resume_url,
               a.documents, a.submitted_at, a.created_at, a.updated_at,
               r.status AS review_status, r.advancement_documents, r.id AS review_id,
               r.reviewer_id,
               r.created_at AS review_created_at, r.updated_at AS review_updated_at
        FROM applications a
        JOIN application_reviews r ON r.application_id = a.id
        WHERE r.status = 'advanced'
          AND ($1::uuid IS NULL OR a.job_post_id = $1)
        ORDER BY a.submitted_at, a.id
        "#,
    )
    .bind(filter.job_post_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to list advanced applications: {error}"))
    })?;

    Ok(Json(applications))
}

pub async fn update_application_review(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(application_id): Path<Uuid>,
    Json(input): Json<ApplicationReviewInput>,
) -> Result<Json<Application>, AppError> {
    let reviewer_id = internal_recruiter_id(&claims)?;
    let status = input.status;
    validate_recruiter_review_status(status)?;
    let documents = advancement_documents(
        &state,
        application_id,
        status == ReviewStatus::Advanced,
        input.advancement_documents,
    )
    .await?;

    let mut transaction = state
        .db
        .begin()
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to begin application review: {error}"))
        })?;

    let saved_status = sqlx::query_scalar::<_, ReviewStatus>(
        r#"
        INSERT INTO application_reviews (
            application_id, reviewer_id, status, advancement_documents
        )
        SELECT id, $2, $3, $4
        FROM applications
        WHERE id = $1
        ON CONFLICT (application_id) DO UPDATE
        SET reviewer_id = EXCLUDED.reviewer_id,
            status = EXCLUDED.status,
            advancement_documents = EXCLUDED.advancement_documents,
            updated_at = now()
        WHERE application_reviews.status <> 'pending_manager'
        RETURNING status
        "#,
    )
    .bind(application_id)
    .bind(reviewer_id)
    .bind(status)
    .bind(documents)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to save application review: {error}")))?
    .ok_or_else(|| {
        AppError::Conflict(
            "the hiring manager must decide an application pending manager input".into(),
        )
    })?;

    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('application', $1, $2, $3, NULL)
        "#,
    )
    .bind(application_id)
    .bind(review_stage(saved_status))
    .bind(reviewer_id)
    .execute(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to record application review: {error}")))?;

    let application = sqlx::query_as::<_, Application>(APPLICATION_WITH_REVIEW_QUERY)
        .bind(application_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to fetch reviewed application: {error}"))
        })?;

    transaction
        .commit()
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to commit application review: {error}"))
        })?;

    Ok(Json(application))
}

pub async fn decide_application_review_as_manager(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(application_id): Path<Uuid>,
    Json(input): Json<ApplicationReviewInput>,
) -> Result<Json<Application>, AppError> {
    authorize_role(
        &claims,
        &[AccountRole::HiringManager],
        "only the hiring manager for the job post can decide this application",
    )?;
    let manager_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("invalid token subject".into()))?;

    let owns_application = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
            SELECT 1
            FROM applications a
            JOIN job_posts p ON p.id = a.job_post_id
            JOIN manager_requests m ON m.id = p.manager_request_id
            WHERE a.id = $1 AND m.manager_id = $2
        )
        "#,
    )
    .bind(application_id)
    .bind(manager_id)
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to verify manager application access: {error}"))
    })?;

    if !owns_application {
        let application_exists =
            sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM applications WHERE id = $1)")
                .bind(application_id)
                .fetch_one(&state.db)
                .await
                .map_err(|error| {
                    AppError::Internal(format!("failed to check application: {error}"))
                })?;
        if !application_exists {
            return Err(AppError::NotFound("application not found".into()));
        }
        return Err(AppError::Forbidden(
            "only the hiring manager for the job post can decide this application".into(),
        ));
    }

    let status = input.status;
    validate_manager_review_status(status)?;
    let documents = advancement_documents(
        &state,
        application_id,
        status == ReviewStatus::Advanced,
        input.advancement_documents,
    )
    .await?;

    let mut transaction = state
        .db
        .begin()
        .await
        .map_err(|error| AppError::Internal(format!("failed to begin manager decision: {error}")))?;

    let saved_status = sqlx::query_scalar::<_, ReviewStatus>(
        r#"
        UPDATE application_reviews r
        SET reviewer_id = $2,
            status = $3,
            advancement_documents = $4,
            updated_at = now()
        FROM applications a
        JOIN job_posts p ON p.id = a.job_post_id
        JOIN manager_requests m ON m.id = p.manager_request_id
        WHERE r.application_id = $1
          AND a.id = r.application_id
          AND m.manager_id = $2
          AND r.status = 'pending_manager'
        RETURNING r.status
        "#,
    )
    .bind(application_id)
    .bind(manager_id)
    .bind(status)
    .bind(documents)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to save manager application decision: {error}"))
    })?;

    let saved_status = saved_status.ok_or_else(|| {
        AppError::Conflict("application is not waiting for a manager decision".into())
    })?;

    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('application', $1, $2, $3, NULL)
        "#,
    )
    .bind(application_id)
    .bind(review_stage(saved_status))
    .bind(manager_id)
    .execute(&mut *transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to record manager decision: {error}")))?;

    let application = sqlx::query_as::<_, Application>(APPLICATION_WITH_REVIEW_QUERY)
        .bind(application_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(|error| {
            AppError::Internal(format!("failed to fetch decided application: {error}"))
        })?;

    transaction.commit().await.map_err(|error| {
        AppError::Internal(format!("failed to commit manager application decision: {error}"))
    })?;

    Ok(Json(application))
}

#[cfg(test)]
mod tests {
    use super::{
        final_journey_status, recruiter_journey_status, vote_journey_status,
        ApplicationJourneyFinalStatus, ApplicationJourneyStageStatus,
    };
    use crate::models::application_reviews::ReviewStatus;
    use crate::models::final_decisions::FinalDecisionStatus;
    use chrono::Utc;

    #[test]
    fn recruiter_review_status_maps_to_journey_status() {
        assert_eq!(
            recruiter_journey_status(Some(ReviewStatus::Advanced)),
            ApplicationJourneyStageStatus::Accepted
        );
        assert_eq!(
            recruiter_journey_status(Some(ReviewStatus::Rejected)),
            ApplicationJourneyStageStatus::Refused
        );
        assert_eq!(
            recruiter_journey_status(Some(ReviewStatus::PendingManager)),
            ApplicationJourneyStageStatus::Pending
        );
        assert_eq!(
            recruiter_journey_status(None),
            ApplicationJourneyStageStatus::Pending
        );
    }

    #[test]
    fn role_vote_is_pending_until_a_vote_is_recorded() {
        assert_eq!(
            vote_journey_status(None, Some(false)),
            ApplicationJourneyStageStatus::Pending
        );
        assert_eq!(
            vote_journey_status(Some(Utc::now()), Some(true)),
            ApplicationJourneyStageStatus::Accepted
        );
        assert_eq!(
            vote_journey_status(Some(Utc::now()), Some(false)),
            ApplicationJourneyStageStatus::Refused
        );
    }

    #[test]
    fn final_decision_maps_to_candidate_outcome() {
        assert_eq!(
            final_journey_status(Some(FinalDecisionStatus::Hired)),
            ApplicationJourneyFinalStatus::Hired
        );
        assert_eq!(
            final_journey_status(Some(FinalDecisionStatus::Rejected)),
            ApplicationJourneyFinalStatus::NotHired
        );
        assert_eq!(
            final_journey_status(Some(FinalDecisionStatus::AdditionalEvalRequired)),
            ApplicationJourneyFinalStatus::Pending
        );
        assert_eq!(
            final_journey_status(None),
            ApplicationJourneyFinalStatus::Pending
        );
    }
}