use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTextTemplate {
    pub name: String,
    #[serde(rename = "isViewedAsPlainText")]
    pub is_viewed_as_plain_text: Option<bool>,
    pub text: Option<String>,
}
