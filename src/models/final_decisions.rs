use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "final_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum FinalDecisionStatus {
    Pending,
    Hired,
    Rejected,
    AdditionalEvalRequired,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct FinalDecision {
    pub id: Uuid,
    pub application_id: Uuid,
    pub job_post_id: Uuid,
    pub job_post_version: i32,
    pub candidate_id: Uuid,
    pub manager_approved: bool,
    pub manager_approved_at: Option<DateTime<Utc>>,
    pub manager_decision_note: Option<String>,
    pub hr_director_approved: bool,
    pub hr_director_approved_at: Option<DateTime<Utc>>,
    pub hr_director_decision_note: Option<String>,
    pub final_status: FinalDecisionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}