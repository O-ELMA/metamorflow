use super::{FlowAssignmentOperator, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignmentItem {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: String,
    pub operator: FlowAssignmentOperator,
    pub value: Option<FlowElementReferenceOrValue>,
}
