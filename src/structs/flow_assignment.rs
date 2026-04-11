use super::{FlowAssignmentItem, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignment {
    #[serde(rename = "assignmentItems")]
    pub assignment_items: Vec<FlowAssignmentItem>,
    pub connector: Option<FlowConnector>,
}
