use serde::Deserialize;
use uuid::Uuid;

use crate::models::application_reviews::ReviewStatus;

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
