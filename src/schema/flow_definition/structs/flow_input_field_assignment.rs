use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowInputFieldAssignment {
    pub field: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
