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

impl FlowCondition {
    pub fn to_apex(&self) -> String {
        let left = self.left_value_reference.as_deref().unwrap_or("null");
        let right = self
            .right_value
            .as_ref()
            .and_then(|v| v.to_apex())
            .unwrap_or_else(|| "null".to_string());

        match self.operator {
            FlowComparisonOperator::EqualTo => format!("{} == {}", left, right),
            FlowComparisonOperator::NotEqualTo => format!("{} != {}", left, right),
            FlowComparisonOperator::GreaterThan => format!("{} > {}", left, right),
            FlowComparisonOperator::GreaterThanOrEqualTo => format!("{} >= {}", left, right),
            FlowComparisonOperator::LessThan => format!("{} < {}", left, right),
            FlowComparisonOperator::LessThanOrEqualTo => format!("{} <= {}", left, right),
            FlowComparisonOperator::IsNull => format!("{} == null", left),
            FlowComparisonOperator::IsEmpty => {
                if right == "true" {
                    format!("{}.isEmpty()", left)
                } else {
                    format!("!{}.isEmpty()", left)
                }
            }
            FlowComparisonOperator::IsBlank => {
                if right == "true" {
                    format!("String.isBlank({})", left)
                } else {
                    format!("!String.isBlank({})", left)
                }
            }
            FlowComparisonOperator::Contains => format!("{}.contains({})", left, right),
            FlowComparisonOperator::StartsWith => format!("{}.startsWith({})", left, right),
            FlowComparisonOperator::EndsWith => format!("{}.endsWith({})", left, right),
            FlowComparisonOperator::In => {
                format!("/* IN: {} in {} */ {}", left, right, right)
            }
            FlowComparisonOperator::HasError => {
                format!("/* HasError: {} */ true", left)
            }
            FlowComparisonOperator::IsChanged => {
                format!("/* IsChanged: {} */ true", left)
            }
            FlowComparisonOperator::WasSelected => {
                format!("/* WasSelected: {} */ true", left)
            }
            FlowComparisonOperator::WasVisited => {
                format!("/* WasVisited: {} */ false", left)
            }
        }
    }
}
