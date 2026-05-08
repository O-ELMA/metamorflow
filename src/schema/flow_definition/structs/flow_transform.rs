use super::{FlowConnector, FlowTransformValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTransform {
    pub name: String,
    #[serde(rename = "apexClass")]
    pub apex_class: Option<String>,
    pub connector: Vec<FlowConnector>,
    #[serde(rename = "dataType")]
    pub data_type: Option<String>,
    #[serde(rename = "isCollection")]
    pub is_collection: Option<bool>,
    #[serde(rename = "objectType")]
    pub object_type: Option<String>,
    pub scale: Option<i32>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
    #[serde(rename = "transformValues")]
    pub transform_values: Vec<FlowTransformValue>,
}

impl FlowTransform {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
