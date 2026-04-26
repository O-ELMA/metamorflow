use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowIcon {
    #[serde(rename = "iconName")]
    pub icon_name: String,
}
