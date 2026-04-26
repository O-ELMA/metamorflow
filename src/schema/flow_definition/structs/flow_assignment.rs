use super::{FlowAssignmentItem, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignment {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignmentItems")]
    pub assignment_items: Vec<FlowAssignmentItem>,
    pub connector: Option<FlowConnector>,
}
