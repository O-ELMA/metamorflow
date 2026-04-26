use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCustomErrorMessage {
    #[serde(rename = "errorMessage")]
    pub error_message: String,
    #[serde(rename = "fieldSelection")]
    pub field_selection: Option<String>,
    #[serde(rename = "isFieldError")]
    pub is_field_error: bool,
}
