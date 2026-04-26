use serde::{Deserialize, Serialize};

use super::FlowConnector;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowExperimentPath {
    pub connector: Option<FlowConnector>,
    pub label: String,
    pub percentage: i32,
}
