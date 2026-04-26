use super::{FlowConnector, FlowInputFieldAssignment, FlowRecordFilter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordUpdate {
    pub name: String,
    pub label: String,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "inputAssignments")]
    pub input_assignments: Option<Vec<FlowInputFieldAssignment>>,
    #[serde(rename = "inputReference")]
    pub input_reference: Option<String>,
    pub object: Option<String>,
}

impl FlowRecordUpdate {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
