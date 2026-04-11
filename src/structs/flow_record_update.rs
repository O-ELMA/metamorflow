use super::{FlowConnector, FlowInputFieldAssignment, FlowRecordFilter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordUpdate {
    pub connector: Option<FlowConnector>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    pub filters: Vec<FlowRecordFilter>,
    #[serde(rename = "inputAssignments")]
    pub input_assignments: Vec<FlowInputFieldAssignment>,
    #[serde(rename = "inputReference")]
    pub input_reference: Option<String>,
    pub object: String,
}
