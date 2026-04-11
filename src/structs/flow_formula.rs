use super::FlowDataType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowFormula {
    #[serde(rename = "dataType")]
    pub data_type: Option<FlowDataType>,
    pub expression: String,
    pub scale: Option<i32>,
}
