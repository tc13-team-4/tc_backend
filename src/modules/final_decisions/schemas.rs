use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::finalist_criterion_marks::FinalistCriterionMark;

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FinalDecisionChoice {
    Agree,
    Disagree,
}

#[derive(Debug, Deserialize)]
pub struct FinalDecisionInput {
    pub decision: FinalDecisionChoice,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveDraftRequest {
    pub percentage: Option<i16>,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitMarkRequest {
    pub percentage: Option<i16>,
    pub note: Option<String>,
    /// Optional optimistic check to prevent submitting against outdated evidence.
    pub expected_evidence_revision: Option<i32>,
}

/// Public display state for a reviewer's score on a criterion.
/// Missing marks and hidden private drafts of other reviewers both report `pending`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewerMarkState {
    Pending,
    Draft,
    Submitted,
}

#[derive(Debug, Serialize)]
pub struct CriterionStatusSummary {
    pub criterion: String,
    pub hiring_manager: ReviewerMarkState,
    pub hr_director: ReviewerMarkState,
}

#[derive(Debug, Serialize)]
pub struct ApplicationFinalistMarksResponse {
    pub application_id: Uuid,
    pub evidence_revision: i32,
    pub marks: Vec<FinalistCriterionMark>,
    pub criteria: Vec<CriterionStatusSummary>,
}
