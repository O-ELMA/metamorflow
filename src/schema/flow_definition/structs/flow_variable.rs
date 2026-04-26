use super::{FlowElementReferenceOrValue, super::enums::FlowDataType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowVariable {
    pub name: String,
    #[serde(rename = "apexClass")]
    pub apex_class: Option<String>,
    #[serde(rename = "dataType")]
    pub data_type: FlowDataType,
    #[serde(rename = "isCollection")]
    pub is_collection: Option<bool>,
    #[serde(rename = "isInput")]
    pub is_input: Option<bool>,
    #[serde(rename = "isOutput")]
    pub is_output: Option<bool>,
    #[serde(rename = "objectType")]
    pub object_type: Option<String>,
    pub scale: Option<i32>,
    pub value: Option<FlowElementReferenceOrValue>,
}
