use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCapabilityInput {
    #[serde(rename = "capabilityInputName")]
    pub capability_input_name: Option<String>,
    #[serde(rename = "dataType")]
    pub data_type: Option<String>,
    #[serde(rename = "isCollection")]
    pub is_collection: Option<bool>,
}
