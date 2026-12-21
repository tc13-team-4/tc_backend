use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMethod {
    #[serde(rename = "type")]
    pub method_type: String,
    pub provider: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "strategy_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum SearchMethodsStatus {
    Draft,
    PendingApproval,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct JobPost {
    pub id: Uuid,
    pub manager_request_id: Uuid,
    pub recruiter_id: Uuid,
    pub title: String,
    pub description: String,
    pub location: String,
    pub qualifications: String,
    pub terms_of_employment: Option<String>,
    pub search_methods: Json<Vec<SearchMethod>>,
    pub search_methods_status: SearchMethodsStatus,
    pub search_methods_approved_by: Option<Uuid>,
    pub search_methods_approved_at: Option<DateTime<Utc>>,
    pub version: i32, //using this we can know which version which condidate is assessed to 
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}