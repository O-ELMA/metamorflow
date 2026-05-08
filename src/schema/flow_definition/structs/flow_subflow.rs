use super::{FlowConnector, FlowSubflowInputAssignment, FlowSubflowOutputAssignment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowSubflow {
    pub name: String,
    pub label: String,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "flowName")]
    pub flow_name: String,
    #[serde(rename = "inputAssignments")]
    pub input_assignments: Option<Vec<FlowSubflowInputAssignment>>,
    #[serde(rename = "outputAssignments")]
    pub output_assignments: Option<Vec<FlowSubflowOutputAssignment>>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
}

impl FlowSubflow {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
