use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCustomProperty {
    pub name: Option<String>,
    pub value: Option<FlowElementReferenceOrValue>,
}
