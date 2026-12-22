use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::email::{HiredCandidateEmail, SmtpEmailSender};
use crate::errors::app_error::AppError;
use crate::models::accounts::{Account, AccountRole};
use crate::models::final_decisions::{FinalDecision, FinalDecisionStatus};
use crate::modules::evaluations::service::application_evaluations_complete;
use crate::modules::final_decisions::schemas::{FinalDecisionChoice, FinalDecisionInput};

#[derive(sqlx::FromRow)]
struct ApplicationContext {
    application_id: Uuid,
    job_post_id: Uuid,
    job_post_version: i32,
    candidate_id: Uuid,
    manager_id: Uuid,
    review_status: Option<String>,
}

async fn load_application_context(
    transaction: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<ApplicationContext, AppError> {
    sqlx::query_as::<_, ApplicationContext>(
        r#"
        SELECT a.id AS application_id, a.job_post_id, a.job_post_version,
               a.candidate_id, mr.manager_id, ar.status::text AS review_status
        FROM applications a
        JOIN job_posts jp ON jp.id = a.job_post_id
        JOIN manager_requests mr ON mr.id = jp.manager_request_id
        LEFT JOIN application_reviews ar ON ar.application_id = a.id
        WHERE a.id = $1
        FOR UPDATE OF a
        "#,
    )
    .bind(application_id)
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!(
            "failed to load final-decision application: {error}"
        ))
    })?
    .ok_or_else(|| AppError::NotFound("application not found".into()))
}

fn approval_value(decision: FinalDecisionChoice) -> bool {
    matches!(decision, FinalDecisionChoice::Agree)
}

fn resolved_status(
    current: &FinalDecision,
    actor_role: AccountRole,
    approval: bool,
) -> FinalDecisionStatus {
    let other_approval = match actor_role {
        AccountRole::HiringManager => current
            .hr_director_approved_at
            .map(|_| current.hr_director_approved),
        AccountRole::HrDirector => current
            .manager_approved_at
            .map(|_| current.manager_approved),
        _ => None,
    };

    match other_approval {
        Some(other_approval) if other_approval == approval => {
            if approval {
                FinalDecisionStatus::Hired
            } else {
                FinalDecisionStatus::Rejected
            }
        }
        _ => FinalDecisionStatus::Pending,
    }
}

fn should_send_hired_email(
    previous_status: FinalDecisionStatus,
    updated_status: FinalDecisionStatus,
) -> bool {
    previous_status == FinalDecisionStatus::Pending && updated_status == FinalDecisionStatus::Hired
}

async fn create_pending_decision(
    transaction: &mut Transaction<'_, Postgres>,
    context: &ApplicationContext,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        INSERT INTO final_decisions (
            application_id, job_post_id, job_post_version, candidate_id
        )
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (application_id) DO NOTHING
        "#,
    )
    .bind(context.application_id)
    .bind(context.job_post_id)
    .bind(context.job_post_version)
    .bind(context.candidate_id)
    .execute(&mut **transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to initialize final decision: {error}")))?;

    Ok(())
}

async fn load_final_decision(
    transaction: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<FinalDecision, AppError> {
    sqlx::query_as::<_, FinalDecision>(
        r#"
        SELECT id, application_id, job_post_id, job_post_version, candidate_id,
               manager_approved, manager_approved_at, manager_decision_note,
               hr_director_approved, hr_director_approved_at, hr_director_decision_note,
               final_status, created_at, updated_at
        FROM final_decisions
        WHERE application_id = $1
        FOR UPDATE
        "#,
    )
    .bind(application_id)
    .fetch_one(&mut **transaction)
    .await
    .map_err(|error| AppError::Internal(format!("failed to load final decision: {error}")))
}

async fn save_vote(
    transaction: &mut Transaction<'_, Postgres>,
    current: &FinalDecision,
    account: &Account,
    decision: FinalDecisionChoice,
    note: Option<&str>,
    status: FinalDecisionStatus,
) -> Result<FinalDecision, AppError> {
    let approval = approval_value(decision);
    let updated = match account.role {
        AccountRole::HiringManager => {
            sqlx::query_as::<_, FinalDecision>(
                r#"
                UPDATE final_decisions
                SET manager_approved = $2,
                    manager_approved_at = now(),
                    manager_decision_note = $3,
                    final_status = $4,
                    updated_at = now()
                WHERE application_id = $1
                RETURNING id, application_id, job_post_id, job_post_version, candidate_id,
                          manager_approved, manager_approved_at, manager_decision_note,
                          hr_director_approved, hr_director_approved_at, hr_director_decision_note,
                          final_status, created_at, updated_at
                "#,
            )
            .bind(current.application_id)
            .bind(approval)
            .bind(note)
            .bind(status)
            .fetch_one(&mut **transaction)
            .await
        }
        AccountRole::HrDirector => {
            sqlx::query_as::<_, FinalDecision>(
                r#"
                UPDATE final_decisions
                SET hr_director_approved = $2,
                    hr_director_approved_at = now(),
                    hr_director_decision_note = $3,
                    final_status = $4,
                    updated_at = now()
                WHERE application_id = $1
                RETURNING id, application_id, job_post_id, job_post_version, candidate_id,
                          manager_approved, manager_approved_at, manager_decision_note,
                          hr_director_approved, hr_director_approved_at, hr_director_decision_note,
                          final_status, created_at, updated_at
                "#,
            )
            .bind(current.application_id)
            .bind(approval)
            .bind(note)
            .bind(status)
            .fetch_one(&mut **transaction)
            .await
        }
        _ => {
            return Err(AppError::Forbidden(
                "only hiring managers and HR Directors can submit final decisions".into(),
            ));
        }
    }
    .map_err(|error| AppError::Internal(format!("failed to save final decision: {error}")))?;

    Ok(updated)
}

pub async fn submit_final_decision(
    db: &PgPool,
    account: &Account,
    application_id: Uuid,
    input: FinalDecisionInput,
    email_sender: Option<&SmtpEmailSender>,
) -> Result<FinalDecision, AppError> {
    if !matches!(
        account.role,
        AccountRole::HiringManager | AccountRole::HrDirector
    ) {
        return Err(AppError::Forbidden(
            "only hiring managers and HR Directors can submit final decisions".into(),
        ));
    }

    let mut transaction = db
        .begin()
        .await
        .map_err(|error| AppError::Internal(format!("failed to begin final decision: {error}")))?;
    let context = load_application_context(&mut transaction, application_id).await?;

    if context.review_status.as_deref() != Some("advanced") {
        return Err(AppError::Conflict(
            "final decisions are only available for advanced applications".into(),
        ));
    }
    if account.role == AccountRole::HiringManager && context.manager_id != account.id {
        return Err(AppError::Forbidden(
            "only the hiring manager responsible for this application can decide".into(),
        ));
    }

    if !application_evaluations_complete(&mut transaction, application_id).await? {
        return Err(AppError::Conflict(
            "final decisions require completed interview evaluations".into(),
        ));
    }
    create_pending_decision(&mut transaction, &context).await?;
    let current = load_final_decision(&mut transaction, application_id).await?;
    let approval = approval_value(input.decision);

    let current_vote = match account.role {
        AccountRole::HiringManager => current
            .manager_approved_at
            .map(|_| current.manager_approved),
        AccountRole::HrDirector => current
            .hr_director_approved_at
            .map(|_| current.hr_director_approved),
        _ => None,
    };
    if current.final_status != FinalDecisionStatus::Pending {
        if current_vote == Some(approval) {
            transaction.commit().await.map_err(|error| {
                AppError::Internal(format!("failed to finish final decision: {error}"))
            })?;
            return Ok(current);
        }
        return Err(AppError::Conflict(
            "the final decision is closed and cannot be changed".into(),
        ));
    }

    let status = resolved_status(&current, account.role, approval);
    let updated = save_vote(
        &mut transaction,
        &current,
        account,
        input.decision,
        input.note.as_deref(),
        status,
    )
    .await?;

    let send_hired_email = should_send_hired_email(current.final_status, updated.final_status);

    let stage = match (account.role, input.decision) {
        (AccountRole::HiringManager, FinalDecisionChoice::Agree) => "manager_final_decision_agreed",
        (AccountRole::HiringManager, FinalDecisionChoice::Disagree) => {
            "manager_final_decision_disagreed"
        }
        (AccountRole::HrDirector, FinalDecisionChoice::Agree) => "hr_final_decision_agreed",
        (AccountRole::HrDirector, FinalDecisionChoice::Disagree) => "hr_final_decision_disagreed",
        _ => {
            return Err(AppError::Forbidden(
                "only hiring managers and HR Directors can submit final decisions".into(),
            ));
        }
    };
    sqlx::query(
        r#"
        INSERT INTO stage_requests (entity_type, entity_id, stage, changed_by, note)
        VALUES ('final_decision', $1, $2, $3, $4)
        "#,
    )
    .bind(application_id)
    .bind(stage)
    .bind(account.id)
    .bind(input.note)
    .execute(&mut *transaction)
    .await
    .map_err(|error| {
        AppError::Internal(format!("failed to record final decision history: {error}"))
    })?;

    transaction
        .commit()
        .await
        .map_err(|error| AppError::Internal(format!("failed to commit final decision: {error}")))?;

    if send_hired_email {
        let Some(sender) = email_sender else {
            eprintln!(
                "application {} was hired, but SMTP is not configured; congratulations email was not sent",
                application_id
            );
            return Ok(updated);
        };

        match sqlx::query_as::<_, HiredCandidateEmail>(
            r#"
            SELECT candidate.email AS recipient_email,
                   candidate.name AS candidate_name,
                   jp.title AS job_title
            FROM applications a
            JOIN accounts candidate ON candidate.id = a.candidate_id
            JOIN job_posts jp ON jp.id = a.job_post_id
            WHERE a.id = $1
            "#,
        )
        .bind(application_id)
        .fetch_one(db)
        .await
        {
            Ok(email) => {
                if let Err(error) = sender.send_hire_congratulations(&email).await {
                    eprintln!(
                        "application {} was hired, but the congratulations email failed: {}",
                        application_id, error
                    );
                }
            }
            Err(error) => {
                eprintln!(
                    "application {} was hired, but candidate details for the congratulations email could not be loaded: {}",
                    application_id, error
                );
            }
        }
    }

    Ok(updated)
}


