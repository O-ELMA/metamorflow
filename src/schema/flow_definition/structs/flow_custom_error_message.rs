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

impl FlowCustomErrorMessage {
    pub fn to_apex(&self) -> String {
        let escaped = self.error_message.replace('\'', "\\'");
        if self.is_field_error {
            if let Some(ref field) = self.field_selection {
                format!("newRecord.{}.addError('{}');", field, escaped)
            } else {
                format!(
                    "newRecord.addError('{}'); // TODO: field_selection missing",
                    escaped
                )
            }
        } else {
            format!("newRecord.addError('{}');", escaped)
        }
    }
}
