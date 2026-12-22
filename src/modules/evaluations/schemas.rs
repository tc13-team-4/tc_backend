use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateEvaluationInput {
    pub skill_assessed: String,
    pub score: Option<i32>,
    pub max_score: Option<i32>,
    pub observations: String,
    pub reasoning: String,
    pub overall_assessment: Option<String>,
}
