use super::flow_element_reference_or_value::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStartInputParameter {
    pub name: Option<String>,
    pub value: Option<FlowElementReferenceOrValue>,
}
