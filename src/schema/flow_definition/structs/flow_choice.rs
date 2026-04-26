use super::{FlowChoiceUserInput, super::enums::FlowDataType, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowChoice {
    #[serde(rename = "choiceIcon")]
    pub choice_icon: Option<String>,
    #[serde(rename = "choiceText")]
    pub choice_text: String,
    #[serde(rename = "dataType")]
    pub data_type: FlowDataType,
    #[serde(rename = "userInput")]
    pub user_input: Option<FlowChoiceUserInput>,
    pub value: Option<FlowElementReferenceOrValue>,
}
