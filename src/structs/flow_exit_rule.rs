use super::FlowCondition;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowExitRule {
    pub conditions: Vec<FlowCondition>,
    pub label: String,
    #[serde(rename = "logicalOperator")]
    pub logical_operator: String,
    #[serde(rename = "ruleOrder")]
    pub rule_order: i32,
}
