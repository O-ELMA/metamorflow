use super::{FlowElementReferenceOrValue, FlowTransformValueActionInputParameter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTransformValueAction {
    #[serde(rename = "actionName")]
    pub action_name: Option<String>,
    #[serde(rename = "actionType")]
    pub action_type: Option<String>,
    #[serde(rename = "actionVersionString")]
    pub action_version_string: Option<String>,
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: Option<String>,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Vec<FlowTransformValueActionInputParameter>,
    #[serde(rename = "outputFieldApiName")]
    pub output_field_api_name: Option<String>,
    #[serde(rename = "transformType")]
    pub transform_type: Option<String>,
    pub value: Option<FlowElementReferenceOrValue>,
}
