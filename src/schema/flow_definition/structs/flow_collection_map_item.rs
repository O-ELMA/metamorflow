use super::{super::enums::FlowAssignmentOperator, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCollectionMapItem {
    #[serde(rename = "assignToFieldReference")]
    pub assign_to_field_reference: String,
    pub operator: FlowAssignmentOperator,
    pub value: Option<FlowElementReferenceOrValue>,
}
