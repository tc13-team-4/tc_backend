use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "interview_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum InterviewStatus {
    Scheduled,
    NotScheduled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "interview_response_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum InterviewResponseStatus {
    Pending,
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Interview {
    pub id: Uuid,
    pub round_id: Uuid,
    pub application_id: Uuid,
    pub candidate_id: Uuid,
    pub job_post_id: Uuid,
    pub job_post_version: i32,
    pub interview_type_id: Uuid,
    pub evaluator_id: Uuid,
    pub scheduled_at: DateTime<Utc>,
    pub status: InterviewStatus,
    pub candidate_response: InterviewResponseStatus,
    pub location: Option<String>,
    #[serde(rename = "type")]
    #[sqlx(rename = "interview_kind")]
    pub interview_kind: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
