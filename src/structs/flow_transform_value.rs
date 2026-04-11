use super::FlowTransformValueAction;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTransformValue {
    #[serde(rename = "transformValueActions")]
    pub transform_value_actions: Vec<FlowTransformValueAction>,
    #[serde(rename = "transformValueName")]
    pub transform_value_name: Option<String>,
    #[serde(rename = "transformValueLabel")]
    pub transform_value_label: Option<String>,
    #[serde(rename = "transformValueDescription")]
    pub transform_value_description: Option<String>,
}
