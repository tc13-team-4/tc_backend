use std::collections::BTreeMap;

use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::middleware::role::ensure_role;
use crate::models::accounts::{Account, AccountRole};
use crate::models::finalist_criterion_marks::{
    CriterionMarkStatus, FinalistCriterionMark, FinalistCriterionMarkRevision,
};
use crate::modules::final_decisions::schemas::{
    ApplicationFinalistMarksResponse, CriterionStatusSummary, ReviewerMarkState, SaveDraftRequest,
    SubmitMarkRequest,
};

const MAX_CRITERION_LEN: usize = 255;

#[derive(Debug, sqlx::FromRow)]
pub struct ApplicationContext {
    pub application_id: Uuid,
    pub manager_id: Uuid,
    pub evidence_revision: i32,
    pub review_status: Option<String>,
}

/// Normalizes a caller-provided criterion name so leading/trailing spaces or
/// letter casing cannot create duplicate rows for the same criterion.
pub fn normalize_criterion(raw: &str) -> Result<String, AppError> {
    let normalized = raw.trim().to_lowercase();
    if normalized.is_empty() {
        return Err(AppError::BadRequest("criterion cannot be blank".into()));
    }
    if normalized.len() > MAX_CRITERION_LEN {
        return Err(AppError::BadRequest(format!(
            "criterion must be at most {MAX_CRITERION_LEN} characters"
        )));
    }
    Ok(normalized)
}

fn validate_percentage(value: i16) -> Result<i16, AppError> {
    if (0..=100).contains(&value) {
        Ok(value)
    } else {
        Err(AppError::BadRequest(
            "percentage must be a whole number between 0 and 100".into(),
        ))
    }
}

fn validate_required_note(raw: Option<String>) -> Result<String, AppError> {
    let note = raw.ok_or_else(|| AppError::BadRequest("note is required on submission".into()))?;
    let trimmed = note.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest(
            "note cannot be empty or whitespace only".into(),
        ));
    }
    Ok(trimmed.to_string())
}

async fn load_application_context(
    db: &PgPool,
    application_id: Uuid,
) -> Result<ApplicationContext, AppError> {
    sqlx::query_as::<_, ApplicationContext>(
        r#"
        SELECT
            a.id AS application_id,
            mr.manager_id AS manager_id,
            a.evidence_revision AS evidence_revision,
            ar.status::text AS review_status
        FROM applications a
        INNER JOIN job_posts jp ON jp.id = a.job_post_id
        INNER JOIN manager_requests mr ON mr.id = jp.manager_request_id
        LEFT JOIN application_reviews ar ON ar.application_id = a.id
        WHERE a.id = $1
        "#,
    )
    .bind(application_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to load application context: {e}")))?
    .ok_or_else(|| AppError::NotFound("application not found".into()))
}

fn ensure_can_score_finalist(account: &Account, ctx: &ApplicationContext) -> Result<(), AppError> {
    ensure_role(
        account,
        &[AccountRole::HiringManager, AccountRole::HrDirector],
    )?;

    if account.role == AccountRole::HiringManager && ctx.manager_id != account.id {
        return Err(AppError::Forbidden(
            "you can only score applications for your own hiring request".into(),
        ));
    }

    if ctx.review_status.as_deref() != Some("advanced") {
        return Err(AppError::BadRequest(
            "only finalist applications (review status 'advanced') can be scored".into(),
        ));
    }

    Ok(())
}

/// Central policy hook for reading *submitted* finalist marks and revisions.
///
/// NOTE: Private drafts of other reviewers are ALWAYS hidden regardless of this
/// function (filtered at the SQL query level in `list_marks` and `list_revisions`).
///
/// TODO(partner): Lock down read access for submitted marks to satisfy B11's
/// unauthorized-read acceptance criteria (e.g. allow only `HrDirector` and the
/// owning `HiringManager`, rejecting all other roles/managers with `Forbidden`).
fn ensure_can_read_submitted_marks(
    _account: &Account,
    _ctx: &ApplicationContext,
) -> Result<(), AppError> {
    Ok(())
}

async fn write_mark(
    db: &PgPool,
    account: &Account,
    ctx: &ApplicationContext,
    criterion: &str,
    status: CriterionMarkStatus,
    percentage: Option<i16>,
    note: Option<String>,
) -> Result<FinalistCriterionMark, AppError> {
    let mut tx = db
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("failed to start transaction: {e}")))?;

    // Lock any existing mark row for this (application, criterion, author)
    // so concurrent edits cannot overwrite revision numbers.
    let existing = sqlx::query_as::<_, FinalistCriterionMark>(
        r#"
        SELECT
            id, application_id, criterion, author_id, author_role, status,
            percentage, note, evidence_revision, current_revision, created_at, updated_at
        FROM finalist_criterion_marks
        WHERE application_id = $1 AND criterion = $2 AND author_id = $3
        FOR UPDATE
        "#,
    )
    .bind(ctx.application_id)
    .bind(criterion)
    .bind(account.id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("failed to lock finalist mark: {e}")))?;

    if let Some(ref current) = existing {
        if current.status == CriterionMarkStatus::Submitted && status == CriterionMarkStatus::Draft
        {
            return Err(AppError::Conflict(
                "mark is already submitted; use the submit endpoint to record a new revision"
                    .into(),
            ));
        }
    }

    let mark = match existing {
        Some(current) => {
            let next_revision = current.current_revision + 1;
            sqlx::query_as::<_, FinalistCriterionMark>(
                r#"
                UPDATE finalist_criterion_marks
                SET
                    author_role = $1,
                    status = $2,
                    percentage = $3,
                    note = $4,
                    evidence_revision = $5,
                    current_revision = $6,
                    updated_at = now()
                WHERE id = $7
                RETURNING
                    id, application_id, criterion, author_id, author_role, status,
                    percentage, note, evidence_revision, current_revision, created_at, updated_at
                "#,
            )
            .bind(account.role)
            .bind(status)
            .bind(percentage)
            .bind(note.as_deref())
            .bind(ctx.evidence_revision)
            .bind(next_revision)
            .bind(current.id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| AppError::Internal(format!("failed to update finalist mark: {e}")))?
        }
        None => sqlx::query_as::<_, FinalistCriterionMark>(
            r#"
            INSERT INTO finalist_criterion_marks (
                application_id, criterion, author_id, author_role, status,
                percentage, note, evidence_revision, current_revision
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 1)
            RETURNING
                id, application_id, criterion, author_id, author_role, status,
                percentage, note, evidence_revision, current_revision, created_at, updated_at
            "#,
        )
        .bind(ctx.application_id)
        .bind(criterion)
        .bind(account.id)
        .bind(account.role)
        .bind(status)
        .bind(percentage)
        .bind(note.as_deref())
        .bind(ctx.evidence_revision)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(format!("failed to create finalist mark: {e}")))?,
    };

    sqlx::query(
        r#"
        INSERT INTO finalist_criterion_mark_revisions (
            mark_id, revision_number, application_id, criterion, author_id,
            author_role, status, percentage, note, evidence_revision
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(mark.id)
    .bind(mark.current_revision)
    .bind(mark.application_id)
    .bind(&mark.criterion)
    .bind(mark.author_id)
    .bind(mark.author_role)
    .bind(mark.status)
    .bind(mark.percentage)
    .bind(mark.note.as_deref())
    .bind(mark.evidence_revision)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("failed to insert mark revision: {e}")))?;

    let stage = match mark.status {
        CriterionMarkStatus::Draft => "finalist_mark_draft_saved",
        CriterionMarkStatus::Submitted => "finalist_mark_submitted",
    };

    // Only log the written note in the shared audit trail for submitted marks;
    // private draft notes stay strictly inside the author-only draft record.
    let audit_note = match mark.status {
        CriterionMarkStatus::Draft => None,
        CriterionMarkStatus::Submitted => Some(format!(
            "criterion={} percentage={} evidence_revision={} note={}",
            mark.criterion,
            mark.percentage.unwrap_or_default(),
            mark.evidence_revision,
            mark.note.as_deref().unwrap_or_default(),
        )),
    };

    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('finalist_criterion_mark', $1, $2, $3, $4)
        "#,
    )
    .bind(mark.id)
    .bind(stage)
    .bind(account.id)
    .bind(audit_note)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("failed to write audit log: {e}")))?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("failed to commit transaction: {e}")))?;

    Ok(mark)
}

pub async fn save_draft(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
    raw_criterion: &str,
    payload: SaveDraftRequest,
) -> Result<FinalistCriterionMark, AppError> {
    let criterion = normalize_criterion(raw_criterion)?;
    let percentage = payload.percentage.map(validate_percentage).transpose()?;
    let ctx = load_application_context(db, application_id).await?;
    ensure_can_score_finalist(account, &ctx)?;

    write_mark(
        db,
        account,
        &ctx,
        &criterion,
        CriterionMarkStatus::Draft,
        percentage,
        payload.note,
    )
    .await
}

pub async fn submit_mark(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
    raw_criterion: &str,
    payload: SubmitMarkRequest,
) -> Result<FinalistCriterionMark, AppError> {
    let criterion = normalize_criterion(raw_criterion)?;
    let raw_percentage = payload
        .percentage
        .ok_or_else(|| AppError::BadRequest("percentage is required on submission".into()))?;
    // Zero (0) is explicitly a valid submitted score.
    let percentage = validate_percentage(raw_percentage)?;
    let note = validate_required_note(payload.note)?;
    let ctx = load_application_context(db, application_id).await?;
    ensure_can_score_finalist(account, &ctx)?;

    if let Some(expected) = payload.expected_evidence_revision {
        if expected != ctx.evidence_revision {
            return Err(AppError::Conflict(format!(
                "evidence revision changed (expected {expected}, current {})",
                ctx.evidence_revision
            )));
        }
    }

    write_mark(
        db,
        account,
        &ctx,
        &criterion,
        CriterionMarkStatus::Submitted,
        Some(percentage),
        Some(note),
    )
    .await
}

async fn load_mark_for_owner_edit(
    db: &PgPool,
    account: &Account,
    mark_id: Uuid,
) -> Result<FinalistCriterionMark, AppError> {
    ensure_role(
        account,
        &[AccountRole::HiringManager, AccountRole::HrDirector],
    )?;

    let mark = sqlx::query_as::<_, FinalistCriterionMark>(
        r#"
        SELECT
            id, application_id, criterion, author_id, author_role, status,
            percentage, note, evidence_revision, current_revision, created_at, updated_at
        FROM finalist_criterion_marks
        WHERE id = $1
        "#,
    )
    .bind(mark_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to load finalist mark: {e}")))?
    .ok_or_else(|| AppError::NotFound("finalist mark not found".into()))?;

    if mark.author_id != account.id {
        return Err(AppError::Forbidden(
            "cross-reviewer edits are not allowed".into(),
        ));
    }

    Ok(mark)
}

pub async fn save_draft_by_id(
    db: &PgPool,
    account: &Account,
    mark_id: Uuid,
    payload: SaveDraftRequest,
) -> Result<FinalistCriterionMark, AppError> {
    let mark = load_mark_for_owner_edit(db, account, mark_id).await?;
    save_draft(db, account, mark.application_id, &mark.criterion, payload).await
}

pub async fn submit_mark_by_id(
    db: &PgPool,
    account: &Account,
    mark_id: Uuid,
    payload: SubmitMarkRequest,
) -> Result<FinalistCriterionMark, AppError> {
    let mark = load_mark_for_owner_edit(db, account, mark_id).await?;
    submit_mark(db, account, mark.application_id, &mark.criterion, payload).await
}

pub async fn list_marks(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
) -> Result<ApplicationFinalistMarksResponse, AppError> {
    let ctx = load_application_context(db, application_id).await?;
    ensure_can_read_submitted_marks(account, &ctx)?;

    // Always hide other reviewers' private drafts.
    let marks = sqlx::query_as::<_, FinalistCriterionMark>(
        r#"
        SELECT
            id, application_id, criterion, author_id, author_role, status,
            percentage, note, evidence_revision, current_revision, created_at, updated_at
        FROM finalist_criterion_marks
        WHERE application_id = $1
          AND (status = 'submitted' OR author_id = $2)
        ORDER BY criterion ASC, author_role ASC, created_at ASC
        "#,
    )
    .bind(application_id)
    .bind(account.id)
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch finalist marks: {e}")))?;

    // Build per-criterion status summaries solely from the marks visible to
    // this caller, so missing scores and hidden drafts both report `pending`.
    let mut by_criterion: BTreeMap<String, (ReviewerMarkState, ReviewerMarkState)> =
        BTreeMap::new();
    for mark in &marks {
        let entry = by_criterion
            .entry(mark.criterion.clone())
            .or_insert((ReviewerMarkState::Pending, ReviewerMarkState::Pending));
        let state = match mark.status {
            CriterionMarkStatus::Draft => ReviewerMarkState::Draft,
            CriterionMarkStatus::Submitted => ReviewerMarkState::Submitted,
        };
        match mark.author_role {
            AccountRole::HiringManager => entry.0 = state,
            AccountRole::HrDirector => entry.1 = state,
            _ => {}
        }
    }

    let criteria = by_criterion
        .into_iter()
        .map(|(criterion, (hiring_manager, hr_director))| CriterionStatusSummary {
            criterion,
            hiring_manager,
            hr_director,
        })
        .collect();

    Ok(ApplicationFinalistMarksResponse {
        application_id: ctx.application_id,
        evidence_revision: ctx.evidence_revision,
        marks,
        criteria,
    })
}

pub async fn list_revisions(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
    raw_criterion: &str,
) -> Result<Vec<FinalistCriterionMarkRevision>, AppError> {
    let criterion = normalize_criterion(raw_criterion)?;
    let ctx = load_application_context(db, application_id).await?;
    ensure_can_read_submitted_marks(account, &ctx)?;

    // Always hide other reviewers' private draft revisions.
    sqlx::query_as::<_, FinalistCriterionMarkRevision>(
        r#"
        SELECT
            id, mark_id, revision_number, application_id, criterion, author_id,
            author_role, status, percentage, note, evidence_revision, created_at
        FROM finalist_criterion_mark_revisions
        WHERE application_id = $1
          AND criterion = $2
          AND (status = 'submitted' OR author_id = $3)
        ORDER BY created_at ASC, revision_number ASC
        "#,
    )
    .bind(application_id)
    .bind(criterion)
    .bind(account.id)
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(format!("failed to fetch mark revisions: {e}")))
}
