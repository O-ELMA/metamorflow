use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowConnector {
    #[serde(rename = "isGoTo")]
    pub is_go_to: Option<bool>,
    #[serde(rename = "targetReference")]
    pub target_reference: Option<String>,
}
