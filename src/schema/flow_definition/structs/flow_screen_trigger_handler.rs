use super::FlowCondition;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenTriggerHandler {
    pub conditions: Vec<FlowCondition>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: String,
    #[serde(rename = "initBehavior")]
    pub init_behavior: String,
    #[serde(rename = "screenActionName")]
    pub screen_action_name: String,
}
