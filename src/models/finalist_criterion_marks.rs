use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::accounts::AccountRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "criterion_mark_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum CriterionMarkStatus {
    Draft,
    Submitted,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FinalistCriterionMark {
    pub id: Uuid,
    pub application_id: Uuid,
    pub criterion: String,
    pub author_id: Uuid,
    pub author_role: AccountRole,
    pub status: CriterionMarkStatus,
    pub percentage: Option<i16>,
    pub note: Option<String>,
    pub evidence_revision: i32,
    pub current_revision: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct FinalistCriterionMarkRevision {
    pub id: Uuid,
    pub mark_id: Uuid,
    pub revision_number: i32,
    pub application_id: Uuid,
    pub criterion: String,
    pub author_id: Uuid,
    pub author_role: AccountRole,
    pub status: CriterionMarkStatus,
    pub percentage: Option<i16>,
    pub note: Option<String>,
    pub evidence_revision: i32,
    pub created_at: DateTime<Utc>,
}
