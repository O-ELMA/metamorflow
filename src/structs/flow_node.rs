use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowNode {
    #[serde(rename = "elementSubtype")]
    pub element_subtype: Option<String>,
    pub label: Option<String>,
    #[serde(rename = "locationX")]
    pub location_x: i32,
    #[serde(rename = "locationY")]
    pub location_y: i32,
}
