use serde::Deserialize;

use crate::models::manager_requests::RequestStatus;

#[derive(Debug, Deserialize)]
pub struct ManagerRequestInput {
    pub job_title: String,
    pub job_responsibility: String,
    pub required_skills: Vec<String>,
    pub number_of_positions: i32,
    pub additional_info: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ManagerRequestFilter {
    pub status: Option<RequestStatus>,
}

#[derive(Debug, Deserialize)]
pub struct DecisionNote {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReturnRequest {
    pub reason: String,
}
