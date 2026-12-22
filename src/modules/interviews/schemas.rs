use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateInterviewInput {
    pub round_id: Uuid,
    pub application_id: Uuid,
    pub interview_type_id: Uuid,
    pub evaluator_id: Uuid,
    pub scheduled_at: DateTime<Utc>,
    pub location: Option<String>,
    #[serde(rename = "type")]
    pub interview_kind: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateInterviewScheduleInput {
    pub evaluator_id: Option<Uuid>,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterviewResponseDecision {
    Accepted,
    Refused,
}

#[derive(Debug, Deserialize)]
pub struct RespondToInterviewInput {
    pub candidate_response: InterviewResponseDecision,
}
