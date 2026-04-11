use super::flow_assignment_item::FlowAssignmentItem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignment {
    #[serde(rename = "assignmentItems")]
    pub assignment_items: Vec<FlowAssignmentItem>,
    pub connector: String,
}
