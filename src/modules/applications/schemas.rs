use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::application_reviews::ReviewStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationJourneyStageStatus {
    Pending,
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationJourneyFinalStatus {
    Pending,
    Hired,
    NotHired,
}

#[derive(Debug, Serialize)]
pub struct ApplicationJourney {
    pub application_id: Uuid,
    pub job_post_id: Uuid,
    pub job_title: String,
    pub submitted_at: DateTime<Utc>,
    pub recruiter_status: ApplicationJourneyStageStatus,
    pub hr_status: ApplicationJourneyStageStatus,
    pub manager_status: ApplicationJourneyStageStatus,
    pub final_status: ApplicationJourneyFinalStatus,
}

#[derive(Debug, Deserialize)]
pub struct ApplicationFilter {
    pub job_post_id: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct ApplicationDocumentInput {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateApplicationInput {
    pub job_post_id: Uuid,
    pub candidate_id: Uuid,
    pub resume_url: String,
    #[serde(default)]
    pub documents: Vec<ApplicationDocumentInput>,
}

#[derive(Debug, Deserialize)]
pub struct ApplicationReviewInput {
    pub status: ReviewStatus,
    #[serde(default)]
    pub advancement_documents: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct AdvancedApplicationsFilter {
    pub job_post_id: Option<Uuid>,
}
