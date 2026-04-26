use super::{super::enums::FlowConstantDataType, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowConstant {
    pub name: String,
    #[serde(rename = "dataType")]
    pub data_type: FlowConstantDataType,
    pub value: Option<FlowElementReferenceOrValue>,
}
