use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowConstant {
    #[serde(rename = "dataType")]
    pub data_type: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
