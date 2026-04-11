use super::flow_experiment_path::FlowExperimentPath;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowExperiment {
    pub duration: Option<i32>,
    #[serde(rename = "durationUnit")]
    pub duration_unit: Option<String>,
    pub paths: Vec<FlowExperimentPath>,
    #[serde(rename = "testGroupPercentage")]
    pub test_group_percentage: Option<i32>,
    #[serde(rename = "type")]
    pub type_: String,
}
