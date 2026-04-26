use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTextTemplate {
    pub name: String,
    #[serde(rename = "isViewedAsPlainText")]
    pub is_viewed_as_plain_text: Option<bool>,
    pub text: Option<String>,
}

impl FlowTextTemplate {
    pub fn to_apex(self: &Self) -> String {
        let mut result = format!("static final String {}", self.name);

        if let Some(ref text) = self.text {
            let escaped_text = text.replace('\'', "\\'");
            result.push_str(&format!(" = '{}'", escaped_text));
        }

        result.push_str(";");
        result
    }
}
