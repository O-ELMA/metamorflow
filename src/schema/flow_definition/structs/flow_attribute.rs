use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAttribute {
    pub value: Option<String>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
}
