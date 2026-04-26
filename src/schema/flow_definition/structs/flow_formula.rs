use super::super::enums::FlowDataType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowFormula {
    pub name: String,
    #[serde(rename = "dataType")]
    pub data_type: Option<FlowDataType>,
    pub expression: String,
    pub scale: Option<i32>,
}

impl FlowFormula {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
