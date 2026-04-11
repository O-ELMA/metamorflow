use super::{
    flow_action_call::FlowActionCall, flow_capability::FlowCapability,
    flow_condition::FlowCondition, flow_connector::FlowConnector,
    flow_data_type_mapping::FlowDataTypeMapping, flow_record_filter::FlowRecordFilter,
    flow_schedule::FlowSchedule, flow_scheduled_path::FlowScheduledPath,
    flow_start_input_parameter::FlowStartInputParameter,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStart {
    pub activation: Option<String>,
    #[serde(rename = "activationTemplate")]
    pub activation_template: Option<String>,
    #[serde(rename = "capabilityTypes")]
    pub capability_types: Option<Vec<FlowCapability>>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Option<Vec<FlowCondition>>,
    #[serde(rename = "dataGraph")]
    pub data_graph: Option<String>,
    #[serde(rename = "dataTypeMappings")]
    pub data_type_mappings: Option<Vec<FlowDataTypeMapping>>,
    #[serde(rename = "doesRequireRecordChangedToMeetCriteria")]
    pub does_require_record_changed_to_meet_criteria: Option<bool>,
    #[serde(rename = "entryType")]
    pub entry_type: Option<String>,
    #[serde(rename = "eventName")]
    pub event_name: Option<String>,
    #[serde(rename = "eventType")]
    pub event_type: Option<String>,
    #[serde(rename = "fanOutAction")]
    pub fan_out_action: Option<FlowActionCall>,
    #[serde(rename = "filterFormula")]
    pub filter_formula: Option<String>,
    #[serde(rename = "filterLogic")]
    pub filter_logic: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "flowRunAsUser")]
    pub flow_run_as_user: Option<String>,
    pub form: Option<String>,
    pub inputs: Option<Vec<FlowStartInputParameter>>,
    pub object: Option<String>,
    #[serde(rename = "prioritizedContactPointsList")]
    pub prioritized_contact_points_list: Option<String>,
    #[serde(rename = "publishSegment")]
    pub publish_segment: Option<bool>,
    #[serde(rename = "recordTriggerType")]
    pub record_trigger_type: Option<String>,
    pub schedule: Option<FlowSchedule>,
    #[serde(rename = "scheduledPaths")]
    pub scheduled_paths: Option<Vec<FlowScheduledPath>>,
    pub segment: Option<String>,
    #[serde(rename = "sendMsgToOneContactPtPerIndv")]
    pub send_msg_to_one_contact_pt_per_indv: Option<bool>,
    #[serde(rename = "timeZoneSidKey")]
    pub time_zone_sid_key: Option<String>,
    #[serde(rename = "triggeringDataGraph")]
    pub triggering_data_graph: Option<String>,
    #[serde(rename = "triggeringDataModelObjectPath")]
    pub triggering_data_model_object_path: Option<String>,
    #[serde(rename = "triggerType")]
    pub trigger_type: Option<String>,
    #[serde(rename = "versionString")]
    pub version_string: Option<String>,
}
