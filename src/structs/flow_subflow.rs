use super::{FlowConnector, FlowSubflowInputAssignment, FlowSubflowOutputAssignment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowSubflow {
    pub connector: Option<FlowConnector>,
    #[serde(rename = "flowName")]
    pub flow_name: String,
    #[serde(rename = "inputAssignments")]
    pub input_assignments: Vec<FlowSubflowInputAssignment>,
    #[serde(rename = "outputAssignments")]
    pub output_assignments: Vec<FlowSubflowOutputAssignment>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: bool,
}
