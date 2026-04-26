use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenStyleSetting {
    #[serde(rename = "propertyName")]
    pub property_name: String,
    #[serde(rename = "propertyValue")]
    pub property_value: FlowElementReferenceOrValue,
    pub scope: String,
}
