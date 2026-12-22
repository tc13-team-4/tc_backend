use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "summary_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum EvaluationSummaryStatus {
    Draft,
    SubmittedToHr,
}

impl Default for EvaluationSummaryStatus {
    fn default() -> Self {
        Self::Draft
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct EvaluationSummary {
    pub id: Uuid,
    pub application_id: Uuid,
    pub recruiter_id: Uuid,
    pub summary: String,
    pub criteria_comparison: Json<Vec<Value>>,
    pub status: EvaluationSummaryStatus,
    pub submitted_to_hr_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}