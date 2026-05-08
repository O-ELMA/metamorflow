use super::{
    FlowActionCall, FlowCapability, FlowCondition, FlowConnector, FlowDataTypeMapping, FlowRecordFilter, FlowSchedule, FlowScheduledPath, FlowStartInputParameter,
    super::enums::{FlowEntryType, FlowRecordFilterOperator, FlowTriggerType, RecordTriggerType},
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

    pub fn to_apex(&self, name: &str) -> String {
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");

        let prefix = match self.trigger_type {
            Some(FlowTriggerType::RecordBeforeSave) | Some(FlowTriggerType::RecordBeforeDelete) => "before",
            Some(FlowTriggerType::RecordAfterSave) => "after",
            _ => return format!("public with sharing class {} {{", name),
        };

        let dml_events: &[&str] = self
            .record_trigger_type
            .as_ref()
            .map(|rt| rt.to_apex())
            .unwrap_or(&["insert", "update"]);

        let events: Vec<String> = dml_events.iter().map(|e| format!("{} {}", prefix, e)).collect();
        format!("trigger {} on {} ({}) {{", name, object, events.join(", "))
    }

    /// Returns the entry point method for this flow start type.
    ///
    /// `input_params` are additional method parameters from flow input variables/constants.
    /// `has_output` controls whether the return type is `Map<String, Object>` (true) or `void` (false).
    pub fn entry_method(&self, input_params: &[String], has_output: bool) -> String {
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");
        let return_type = if has_output { "Map<String, Object>" } else { "void" };

        if !self.is_trigger() {
            if input_params.is_empty() {
                return format!("@InvocableMethod(label='Flow')\n    public static {} execute()", return_type);
            } else {
                return format!("@InvocableMethod(label='Flow')\n    public static {} execute({})", return_type, input_params.join(", "));
            }
        }

        let params = match self.record_trigger_type.as_ref() {
            Some(RecordTriggerType::Create) => {
                if input_params.is_empty() {
                    format!("Map<Id, {}> newMap", object)
                } else {
                    format!("Map<Id, {}> newMap, {}", object, input_params.join(", "))
                }
            }
            Some(RecordTriggerType::Update) | Some(RecordTriggerType::CreateAndUpdate) => {
                if input_params.is_empty() {
                    format!("Map<Id, {}> newMap, Map<Id, {}> oldMap", object, object)
                } else {
                    format!("Map<Id, {}> newMap, Map<Id, {}> oldMap, {}", object, object, input_params.join(", "))
                }
            }
            Some(RecordTriggerType::Delete) => {
                if input_params.is_empty() {
                    format!("Map<Id, {}> oldMap", object)
                } else {
                    format!("Map<Id, {}> oldMap, {}", object, input_params.join(", "))
                }
            }
            _ => {
                if input_params.is_empty() {
                    format!("Map<Id, {}> newMap, Map<Id, {}> oldMap", object, object)
                } else {
                    format!("Map<Id, {}> newMap, Map<Id, {}> oldMap, {}", object, object, input_params.join(", "))
                }
            }
        };

        format!("public static {} execute({})", return_type, params)
    }

    pub fn trigger_loop_var(&self) -> Option<&str> {
        if !self.is_trigger() { return None; }
        match self.record_trigger_type.as_ref() {
            Some(RecordTriggerType::Delete) => Some("oldRecord"),
            _ => Some("newRecord"),
        }
    }

    pub fn trigger_loop(&self) -> Option<String> {
        let var = self.trigger_loop_var()?;
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");
        let map = match self.record_trigger_type.as_ref() {
            Some(RecordTriggerType::Delete) => "oldMap",
            _ => "newMap",
        };
        Some(format!("for ({} {} : {}.values()) {{", object, var, map))
    }

    fn translate_formula(&self, formula: &str) -> String {
        let mut result = formula.to_string();
        result = result.replace("&apos;", "'");
        result = result.replace("&amp;", "&");
        result = result.replace("&gt;", ">");
        result = result.replace("&lt;", "<");

        result = Self::replace_merge_fields(&result, "{!$Record__Prior.", "oldMap.get(newRecord.Id).");
        result = Self::replace_merge_fields(&result, "{!$Record.", "newRecord.");

        result = result.replace(" = ", " == ");
        result = result.replace(" != ", " != ");

        result
    }

    fn replace_merge_fields(input: &str, prefix: &str, replacement: &str) -> String {
        let mut result = String::with_capacity(input.len());
        let mut i = 0;
        while i < input.len() {
            if input[i..].starts_with(prefix) {
                i += prefix.len();
                result.push_str(replacement);
                while i < input.len() && input.chars().nth(i) != Some('}') {
                    result.push(input.chars().nth(i).unwrap());
                    i += 1;
                }
                if i < input.len() { i += 1; }
            } else {
                result.push(input.chars().nth(i).unwrap());
                i += 1;
            }
        }
        result
    }

    fn filter_to_apex(&self, f: &FlowRecordFilter) -> String {
        let prefix = self.trigger_loop_var().unwrap_or("newRecord");
        let field_path = format!("{}.{}", prefix, f.field);
        let val = f.value.as_ref().and_then(|v| v.to_apex()).unwrap_or_else(|| "null".to_string());

        match f.operator {
            FlowRecordFilterOperator::IsNull => format!("{} == null", field_path),
            FlowRecordFilterOperator::EqualTo => format!("{} == {}", field_path, val),
            FlowRecordFilterOperator::NotEqualTo => format!("{} != {}", field_path, val),
            FlowRecordFilterOperator::GreaterThan => format!("{} > {}", field_path, val),
            FlowRecordFilterOperator::GreaterThanOrEqualTo => format!("{} >= {}", field_path, val),
            FlowRecordFilterOperator::LessThan => format!("{} < {}", field_path, val),
            FlowRecordFilterOperator::LessThanOrEqualTo => format!("{} <= {}", field_path, val),
            FlowRecordFilterOperator::Contains => format!("{}.contains({})", field_path, val),
            FlowRecordFilterOperator::StartsWith => format!("{}.startsWith({})", field_path, val),
            FlowRecordFilterOperator::EndsWith => format!("{}.endsWith({})", field_path, val),
        }
    }

    fn filters_to_apex(&self) -> Option<String> {
        let filters = self.filters.as_ref()?;
        if filters.is_empty() { return None; }

        if let Some(ref logic) = self.filter_logic {
            let parts: Vec<&str> = logic.split_whitespace().collect();
            let mut result = String::new();
            for part in parts {
                if let Ok(idx) = part.parse::<usize>() {
                    if idx > 0 && idx <= filters.len() {
                        if !result.is_empty() { result.push(' '); }
                        result.push_str(&self.filter_to_apex(&filters[idx - 1]));
                    }
                } else {
                    let op = match part {
                        "AND" => "&&",
                        "OR" => "||",
                        _ => part,
                    };
                    result.push(' ');
                    result.push_str(op);
                    result.push(' ');
                }
            }
            Some(result)
        } else {
            Some(filters.iter().map(|f| self.filter_to_apex(f)).collect::<Vec<_>>().join(" && "))
        }
    }

    pub fn entry_condition(&self) -> Option<String> {
        if let Some(ref formula) = self.filter_formula {
            let condition = self.translate_formula(formula);
            return Some(if self.does_require_record_changed_to_meet_criteria.unwrap_or(false) {
                let prior_formula = condition
                    .replace("newRecord.", "newRecord.")
                    .replace("oldMap.get(newRecord.Id).", "OLD__PRIOR.");
                let old_condition = prior_formula
                    .replace("newRecord.", "oldMap.get(newRecord.Id).")
                    .replace("OLD__PRIOR.", "newRecord.");
                format!("({}) && !({})", condition, old_condition)
            } else {
                condition
            });
        }

        self.filters_to_apex().map(|condition| {
            if self.does_require_record_changed_to_meet_criteria.unwrap_or(false) {
                let old_condition = condition.replace("newRecord.", "oldMap.get(newRecord.Id).");
                format!("({}) && !({})", condition, old_condition)
            } else {
                condition
            }
        })
    }

    pub fn needs_old_map(&self) -> bool {
        if !self.is_trigger() { return false; }
        matches!(
            self.record_trigger_type.as_ref(),
            Some(RecordTriggerType::Update) | Some(RecordTriggerType::CreateAndUpdate)
        ) || self.filter_formula.as_ref().is_some_and(|f| f.contains("$Record__Prior"))
            || self.does_require_record_changed_to_meet_criteria.unwrap_or(false)
    }
}