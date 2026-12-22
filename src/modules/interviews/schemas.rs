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
