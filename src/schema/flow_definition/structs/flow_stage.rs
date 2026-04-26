use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStage {
    #[serde(rename = "isActive")]
    pub is_active: bool,
    pub label: Option<String>,
    #[serde(rename = "stageOrder")]
    pub stage_order: Option<i32>,
}
