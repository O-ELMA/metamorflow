use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenActionInputParameter {
    pub name: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
