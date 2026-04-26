use super::{FlowAttribute, FlowCondition, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRule {
    pub name: String,
    pub attributes: Option<Vec<FlowAttribute>>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Vec<FlowCondition>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "doesRequireRecordChangedToMeetCriteria")]
    pub does_require_record_changed_to_meet_criteria: Option<bool>,
    pub label: String,
}
