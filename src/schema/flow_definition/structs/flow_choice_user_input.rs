use super::FlowInputValidationRule;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowChoiceUserInput {
    #[serde(rename = "isRequired")]
    pub is_required: bool,
    #[serde(rename = "promptText")]
    pub prompt_text: String,
    #[serde(rename = "validationRule")]
    pub validation_rule: Option<FlowInputValidationRule>,
}
