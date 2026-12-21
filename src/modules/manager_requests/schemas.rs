use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ManagerRequestInput {
    pub job_title: String,
    pub job_responsibility: String,
    pub required_skills: Vec<String>,
    pub number_of_positions: i32,
    pub additional_info: Option<String>,
}
