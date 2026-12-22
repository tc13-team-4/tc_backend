use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Evaluation {
    pub id: Uuid,
    pub interview_id: Uuid,
    pub evaluator_id: Uuid,
    pub skill_assessed: String,
    pub score: Option<i32>,
    pub max_score: i32,
    pub observations: String,
    pub reasoning: String,
    pub overall_assessment: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}