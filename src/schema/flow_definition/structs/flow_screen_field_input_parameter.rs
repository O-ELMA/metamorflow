use super::super::structs::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenFieldInputParameter {
    pub name: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
