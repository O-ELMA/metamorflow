use super::{
    FlowActionCall, FlowApexPluginCall, FlowAssignment, FlowChoice, FlowCollectionFilterCriteria,
    FlowCollectionProcessor, FlowConstant, FlowCustomError, FlowCustomProperty, FlowDecision,
    FlowDynamicChoiceSet, FlowEnvironment, FlowExitRule, FlowExperiment, FlowFormula, FlowLoop,
    FlowMetadataValue, FlowNodeGroup, FlowOrchestratedStage, FlowProcessType, FlowRecordCreate,
    FlowRecordDelete, FlowRecordLookup, FlowRecordRollback, FlowRecordUpdate, FlowRunInMode,
    FlowScreen, FlowStage, FlowStart, FlowStep, FlowSubflow, FlowTextTemplate, FlowTransform,
    FlowVariable, FlowVersionStatus, FlowWait,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    #[serde(rename = "actionCalls")]
    pub action_calls: Option<Vec<FlowActionCall>>,
    #[serde(rename = "apexPluginCalls")]
    pub apex_plugin_calls: Option<Vec<FlowApexPluginCall>>,
    #[serde(rename = "apiVersion")]
    pub api_version: Option<f64>,
    #[serde(rename = "areMetricsLoggedToDataCloud")]
    pub are_metrics_logged_to_data_cloud: Option<bool>,
    #[serde(rename = "assignments")]
    pub assignments: Option<Vec<FlowAssignment>>,
    #[serde(rename = "choices")]
    pub choices: Option<Vec<FlowChoice>>,
    #[serde(rename = "collectionFilterCriteria")]
    pub collection_filter_criteria: Option<Vec<FlowCollectionFilterCriteria>>,
    #[serde(rename = "collectionProcessors")]
    pub collection_processors: Option<Vec<FlowCollectionProcessor>>,
    #[serde(rename = "constants")]
    pub constants: Option<Vec<FlowConstant>>,
    #[serde(rename = "customErrors")]
    pub custom_errors: Option<Vec<FlowCustomError>>,
    #[serde(rename = "customProperties")]
    pub custom_properties: Option<Vec<FlowCustomProperty>>,
    #[serde(rename = "decisions")]
    pub decisions: Option<Vec<FlowDecision>>,
    pub description: Option<String>,
    #[serde(rename = "dynamicChoiceSets")]
    pub dynamic_choice_sets: Option<Vec<FlowDynamicChoiceSet>>,
    pub environments: Option<FlowEnvironment>,
    #[serde(rename = "exitRules")]
    pub exit_rules: Option<Vec<FlowExitRule>>,
    pub experiments: Option<Vec<FlowExperiment>>,
    pub formulas: Option<Vec<FlowFormula>>,
    pub groups: Option<Vec<FlowNodeGroup>>,
    #[serde(rename = "fullName")]
    pub full_name: Option<String>,
    #[serde(rename = "interviewLabel")]
    pub interview_label: Option<String>,
    #[serde(rename = "isAdditionalPermissionRequiredToRun")]
    pub is_additional_permission_required_to_run: Option<bool>,
    #[serde(rename = "isTemplate")]
    pub is_template: Option<bool>,
    pub label: Option<String>,
    pub loops: Option<Vec<FlowLoop>>,
    #[serde(rename = "migratedFromWorkflowRuleName")]
    pub migrated_from_workflow_rule_name: Option<String>,
    #[serde(rename = "orchestratedStages")]
    pub orchestrated_stages: Option<Vec<FlowOrchestratedStage>>,
    #[serde(rename = "processMetadataValues")]
    pub process_metadata_values: Option<Vec<FlowMetadataValue>>,
    #[serde(rename = "processType")]
    pub process_type: Option<FlowProcessType>,
    #[serde(rename = "recordCreates")]
    pub record_creates: Option<Vec<FlowRecordCreate>>,
    #[serde(rename = "recordDeletes")]
    pub record_deletes: Option<Vec<FlowRecordDelete>>,
    #[serde(rename = "recordLookups")]
    pub record_lookups: Option<Vec<FlowRecordLookup>>,
    #[serde(rename = "recordRollbacks")]
    pub record_rollbacks: Option<Vec<FlowRecordRollback>>,
    #[serde(rename = "recordUpdates")]
    pub record_updates: Option<Vec<FlowRecordUpdate>>,
    #[serde(rename = "runInMode")]
    pub run_in_mode: Option<FlowRunInMode>,
    pub screens: Option<Vec<FlowScreen>>,
    pub segment: Option<String>,
    pub stages: Option<Vec<FlowStage>>,
    pub start: Option<Vec<FlowStart>>,
    #[serde(rename = "startElementReference")]
    pub start_element_reference: Option<String>,
    pub status: Option<FlowVersionStatus>,
    pub steps: Option<Vec<FlowStep>>,
    pub subflows: Option<Vec<FlowSubflow>>,
    #[serde(rename = "textTemplates")]
    pub text_templates: Option<Vec<FlowTextTemplate>>,
    #[serde(rename = "timeZoneSidKey")]
    pub time_zone_sid_key: Option<String>,
    pub transforms: Option<Vec<FlowTransform>>,
    #[serde(rename = "triggerOrder")]
    pub trigger_order: Option<i32>,
    pub variables: Option<Vec<FlowVariable>>,
    pub waits: Option<Vec<FlowWait>>,
}
