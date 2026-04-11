use super::{
    flow_attribute::FlowAttribute, flow_condition::FlowCondition, flow_connector::FlowConnector,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRule {
    pub attributes: Vec<FlowAttribute>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Vec<FlowCondition>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "doesRequireRecordChangedToMeetCriteria")]
    pub does_require_record_changed_to_meet_criteria: Option<bool>,
    pub label: String,
}
