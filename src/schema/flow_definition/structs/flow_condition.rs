use super::{super::enums::FlowComparisonOperator, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCondition {
    #[serde(rename = "aggregationOperator")]
    pub aggregation_operator: Option<String>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    #[serde(rename = "conditionType")]
    pub condition_type: Option<String>,
    pub conditions: Option<Vec<FlowCondition>>,
    #[serde(rename = "leftValueReference")]
    pub left_value_reference: Option<String>,
    pub operator: FlowComparisonOperator,
    #[serde(rename = "rightValue")]
    pub right_value: Option<FlowElementReferenceOrValue>,
}
