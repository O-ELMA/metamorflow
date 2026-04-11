use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStep {
    pub connectors: Vec<FlowConnector>,
}
