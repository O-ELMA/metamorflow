use super::{super::enums::FlowDataType, FlowTransformValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowInlineTransform {
    #[serde(rename = "apexClass")]
    pub apex_class: Option<String>,
    #[serde(rename = "dataType")]
    pub data_type: FlowDataType,
    #[serde(rename = "isCollection")]
    pub is_collection: Option<bool>,
    #[serde(rename = "transformValues")]
    pub transform_values: Vec<FlowTransformValue>,
}
