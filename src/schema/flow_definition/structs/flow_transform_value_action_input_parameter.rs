use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTransformValueActionInputParameter {
    pub name: Option<String>,
    pub value: Option<FlowElementReferenceOrValue>,
}
