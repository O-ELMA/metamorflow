use super::FlowCondition;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowVisibilityRule {
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Option<Vec<FlowCondition>>,
}
