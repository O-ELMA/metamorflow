use super::{
    FlowActionCall, FlowCapability, FlowCondition, FlowConnector, FlowDataTypeMapping, FlowRecordFilter, FlowSchedule, FlowScheduledPath, FlowStartInputParameter,
    super::enums::{FlowEntryType, FlowTriggerType, RecordTriggerType},
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStart {
    pub activation: Option<String>,
    #[serde(rename = "activationTemplate")]
    pub activation_template: Option<String>,
    #[serde(rename = "capabilityTypes")]
    pub capability_types: Option<Vec<FlowCapability>>,
    pub connector: FlowConnector,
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
    pub entry_type: Option<FlowEntryType>,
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
    pub record_trigger_type: Option<RecordTriggerType>,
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
    pub trigger_type: Option<FlowTriggerType>,
    #[serde(rename = "versionString")]
    pub version_string: Option<String>,
}

impl FlowStart {
    pub fn is_trigger(&self) -> bool {
        matches!(
            self.trigger_type,
            Some(FlowTriggerType::RecordBeforeSave)
                | Some(FlowTriggerType::RecordAfterSave)
                | Some(FlowTriggerType::RecordBeforeDelete)
        )
    }

    /// Returns the opening line of the Apex shell (class or trigger declaration).
    pub fn to_apex(&self, name: &str) -> String {
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");

        match self.trigger_type {
            Some(FlowTriggerType::RecordBeforeSave) => {
                format!("trigger {} on {} (before insert, before update) {{", name, object)
            }
            Some(FlowTriggerType::RecordAfterSave) => {
                format!("trigger {} on {} (after insert, after update) {{", name, object)
            }
            Some(FlowTriggerType::RecordBeforeDelete) => {
                format!("trigger {} on {} (before delete) {{", name, object)
            }
            _ => {
                format!("public with sharing class {} {{", name)
            }
        }
    }

    /// Returns the entry point method for this flow start type.
    ///
    /// `input_params` are additional method parameters from flow input variables/constants.
    /// `has_output` controls whether the return type is `Map<String, Object>` (true) or `void` (false).
    pub fn entry_method(&self, input_params: &[String], has_output: bool) -> String {
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");
        let return_type = if has_output { "Map<String, Object>" } else { "void" };

        match self.trigger_type {
            Some(FlowTriggerType::RecordBeforeSave) | Some(FlowTriggerType::RecordAfterSave) => {
                if input_params.is_empty() {
                    format!(
                        "public static {} execute(List<{}> newRecords, Map<Id, {}> oldMap)",
                        return_type, object, object
                    )
                } else {
                    format!(
                        "public static {} execute(List<{}> newRecords, Map<Id, {}> oldMap, {})",
                        return_type, object, object, input_params.join(", ")
                    )
                }
            }
            Some(FlowTriggerType::RecordBeforeDelete) => {
                if input_params.is_empty() {
                    format!("public static {} execute(List<{}> oldRecords)", return_type, object)
                } else {
                    format!("public static {} execute(List<{}> oldRecords, {})", return_type, object, input_params.join(", "))
                }
            }
            _ => {
                if input_params.is_empty() {
                    format!("@InvocableMethod(label='Flow')\n    public static {} execute()", return_type)
                } else {
                    format!("@InvocableMethod(label='Flow')\n    public static {} execute({})", return_type, input_params.join(", "))
                }
            }
        }
    }
}