use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDataTypeMapping {
    #[serde(rename = "apexClass")]
    pub apex_class: Option<String>,
    #[serde(rename = "typeName")]
    pub type_name: String,
    #[serde(rename = "typeValue")]
    pub type_value: Option<String>,
}
