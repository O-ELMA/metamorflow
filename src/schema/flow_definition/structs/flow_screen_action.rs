use super::FlowScreenActionInputParameter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenAction {
    #[serde(rename = "actionName")]
    pub action_name: String,
    #[serde(rename = "actionType")]
    pub action_type: String,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Vec<FlowScreenActionInputParameter>,
    pub label: String,
    #[serde(rename = "nameSegment")]
    pub name_segment: Option<String>,
    #[serde(rename = "versionString")]
    pub version_string: Option<String>,
}
