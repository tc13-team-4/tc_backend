use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Type;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "request_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum RequestStatus {
    Pending,
    Approved,
    Rejected,
    ReturnedForClarification,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ManagerRequest {
    pub id: Uuid,
    pub manager_id: Uuid,
    pub job_title: String,
    pub job_responsibility: String,
    pub required_skills: Vec<String>,
    pub number_of_positions: i32,
    pub additional_info: Option<String>,
    pub status: RequestStatus,
    pub returned_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}