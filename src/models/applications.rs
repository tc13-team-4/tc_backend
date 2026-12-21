use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

use crate::models::application_reviews::ReviewStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationDocument {
    pub name: String,
    pub url: String,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Application {
    pub id: Uuid,
    pub job_post_id: Uuid,
    pub job_post_version: i32,
    pub candidate_id: Uuid,
    pub resume_url: String,
    pub documents: Json<Vec<ApplicationDocument>>,
    pub submitted_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub review_status: ReviewStatus,
    pub advancement_documents: Option<Json<Vec<String>>>,
    pub review_id: Option<Uuid>,
    pub reviewer_id: Option<Uuid>,
    pub review_created_at: Option<DateTime<Utc>>,
    pub review_updated_at: Option<DateTime<Utc>>,
}