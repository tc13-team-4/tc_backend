use serde::Deserialize;
use uuid::Uuid;

use crate::models::job_posts::SearchMethod;
use crate::modules::manager_requests::schemas::DecisionNote;

#[derive(Debug, Deserialize)]
pub struct CreateJobPostInput {
    pub manager_request_id: Uuid,
    pub location: String,
    pub terms_of_employment: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateJobPostInput {
    pub title: String,
    pub description: String,
    pub location: String,
    pub qualifications: String,
    pub terms_of_employment: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSearchMethodsInput {
    pub methods: Vec<SearchMethod>,
}

pub type SearchMethodsDecisionInput = DecisionNote;
