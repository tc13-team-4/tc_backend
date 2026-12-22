use serde::Deserialize;
use serde_json::Value;

use crate::models::evaluation_summaries::EvaluationSummaryStatus;

#[derive(Debug, Deserialize)]
pub struct CreateEvaluationSummaryInput {
    pub summary: String,
    #[serde(default)]
    pub criteria_comparison: Vec<Value>,
    #[serde(default)]
    pub status: EvaluationSummaryStatus,
}
