use super::{FlowAssignmentItem, FlowConnector};
use crate::schema::codegen::CodegenContext;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignment {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignmentItems")]
    pub assignment_items: Vec<FlowAssignmentItem>,
    pub connector: Option<FlowConnector>,
}

impl FlowAssignment {
    pub fn to_apex(self: &Self, ctx: &CodegenContext) -> String {
        self.assignment_items
            .iter()
            .map(|item| item.to_apex(ctx))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
