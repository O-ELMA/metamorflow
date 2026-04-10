use serde::{Deserialize, Serialize};

use super::{
    FlowActionCall, FlowApexPluginCall, FlowAssignment, FlowChoice, FlowCollectionFilterCriteria,
    FlowCollectionProcessor, FlowConstant, FlowCustomError, FlowCustomProperty, FlowDecision,
    FlowDynamicChoiceSet, FlowEnvironment, FlowExitRule, FlowExperiment, FlowFormula, FlowLoop,
    FlowMetadataValue, FlowNodeGroup, FlowOrchestratedStage, FlowProcessType, FlowRecordCreate,
    FlowRecordDelete, FlowRecordLookup, FlowRecordRollback, FlowRecordUpdate, FlowRunInMode,
    FlowScreen, FlowStage, FlowStart, FlowStep, FlowSubflow, FlowTextTemplate, FlowTransform,
    FlowVariable, FlowVersionStatus, FlowWait,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    #[serde(rename = "actionCalls")]
    pub action_calls: Vec<FlowActionCall>,
    #[serde(rename = "apexPluginCalls")]
    pub apex_plugin_calls: Vec<FlowApexPluginCall>,
    #[serde(rename = "apiVersion")]
    pub api_version: Option<f64>,
    #[serde(rename = "areMetricsLoggedToDataCloud")]
    pub are_metrics_logged_to_data_cloud: Option<bool>,
    #[serde(rename = "assignments")]
    pub assignments: Vec<FlowAssignment>,
    #[serde(rename = "choices")]
    pub choices: Vec<FlowChoice>,
    #[serde(rename = "collectionFilterCriteria")]
    pub collection_filter_criteria: Vec<FlowCollectionFilterCriteria>,
    #[serde(rename = "collectionProcessors")]
    pub collection_processors: Vec<FlowCollectionProcessor>,
    #[serde(rename = "constants")]
    pub constants: Vec<FlowConstant>,
    #[serde(rename = "customErrors")]
    pub custom_errors: Vec<FlowCustomError>,
    #[serde(rename = "customProperties")]
    pub custom_properties: Vec<FlowCustomProperty>,
    #[serde(rename = "decisions")]
    pub decisions: Vec<FlowDecision>,
    pub description: Option<String>,
    #[serde(rename = "dynamicChoiceSets")]
    pub dynamic_choice_sets: Vec<FlowDynamicChoiceSet>,
    pub environments: Option<FlowEnvironment>,
    #[serde(rename = "exitRules")]
    pub exit_rules: Vec<FlowExitRule>,
    pub experiments: Vec<FlowExperiment>,
    pub formulas: Vec<FlowFormula>,
    pub groups: Vec<FlowNodeGroup>,
    #[serde(rename = "fullName")]
    pub full_name: Option<String>,
    #[serde(rename = "interviewLabel")]
    pub interview_label: Option<String>,
    #[serde(rename = "isAdditionalPermissionRequiredToRun")]
    pub is_additional_permission_required_to_run: Option<bool>,
    #[serde(rename = "isTemplate")]
    pub is_template: Option<bool>,
    pub label: Option<String>,
    pub loops: Vec<FlowLoop>,
    #[serde(rename = "migratedFromWorkflowRuleName")]
    pub migrated_from_workflow_rule_name: Option<String>,
    #[serde(rename = "orchestratedStages")]
    pub orchestrated_stages: Vec<FlowOrchestratedStage>,
    #[serde(rename = "processMetadataValues")]
    pub process_metadata_values: Vec<FlowMetadataValue>,
    #[serde(rename = "processType")]
    pub process_type: Option<FlowProcessType>,
    #[serde(rename = "recordCreates")]
    pub record_creates: Vec<FlowRecordCreate>,
    #[serde(rename = "recordDeletes")]
    pub record_deletes: Vec<FlowRecordDelete>,
    #[serde(rename = "recordLookups")]
    pub record_lookups: Vec<FlowRecordLookup>,
    #[serde(rename = "recordRollbacks")]
    pub record_rollbacks: Vec<FlowRecordRollback>,
    #[serde(rename = "recordUpdates")]
    pub record_updates: Vec<FlowRecordUpdate>,
    #[serde(rename = "runInMode")]
    pub run_in_mode: Option<FlowRunInMode>,
    pub screens: Vec<FlowScreen>,
    pub segment: Option<String>,
    pub stages: Vec<FlowStage>,
    pub start: Vec<FlowStart>,
    #[serde(rename = "startElementReference")]
    pub start_element_reference: Option<String>,
    pub status: Option<FlowVersionStatus>,
    pub steps: Vec<FlowStep>,
    pub subflows: Vec<FlowSubflow>,
    #[serde(rename = "textTemplates")]
    pub text_templates: Vec<FlowTextTemplate>,
    #[serde(rename = "timeZoneSidKey")]
    pub time_zone_sid_key: Option<String>,
    pub transforms: Vec<FlowTransform>,
    #[serde(rename = "triggerOrder")]
    pub trigger_order: Option<i32>,
    pub variables: Vec<FlowVariable>,
    pub waits: Vec<FlowWait>,
}
