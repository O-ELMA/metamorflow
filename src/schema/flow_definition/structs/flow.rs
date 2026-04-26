use super::{
    FlowActionCall, FlowApexPluginCall, FlowAssignment, FlowChoice, FlowCollectionFilterCriteria,
    FlowCollectionProcessor, FlowConstant, FlowCustomError, FlowCustomProperty, FlowDecision,
    FlowDynamicChoiceSet, FlowExitRule, FlowExperiment, FlowFormula, FlowLoop,
    FlowMetadataValue, FlowNodeGroup, FlowOrchestratedStage,
    FlowRecordCreate, FlowRecordDelete, FlowRecordLookup, FlowRecordRollback, FlowRecordUpdate,
    FlowScreen, FlowStage, FlowStart, FlowStep, FlowSubflow, FlowTextTemplate,
    FlowTransform, FlowWait, FlowVariable,
};
use super::super::enums::{FlowRunInMode, FlowEnvironment, FlowProcessType, FlowVersionStatus};
use crate::schema::codegen::{FlowNodeKind, ProcessedFlow};

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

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
    pub process_type: FlowProcessType,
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
    pub start: FlowStart,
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

impl Flow {
    // We support only Record-triggered flows; Auto-launched flows, and Schedueled flows
    pub fn is_convertable(self: &Self) -> bool {
        self.screens.is_none() && self.process_type.is_convertable()
    }

    pub fn preprocess(&self) -> ProcessedFlow<'_> {
        let mut node_map = HashMap::new();

        if let Some(ref items) = self.action_calls {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::ActionCall(i));
            }
        }
        if let Some(ref items) = self.apex_plugin_calls {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::ApexPluginCall(i));
            }
        }
        if let Some(ref items) = self.assignments {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Assignment(i));
            }
        }
        if let Some(ref items) = self.collection_processors {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::CollectionProcessor(i));
            }
        }
        if let Some(ref items) = self.custom_errors {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::CustomError(i));
            }
        }
        if let Some(ref items) = self.decisions {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Decision(i));
            }
        }
        if let Some(ref items) = self.loops {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Loop(i));
            }
        }
        if let Some(ref items) = self.orchestrated_stages {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::OrchestratedStage(i));
            }
        }
        if let Some(ref items) = self.record_creates {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::RecordCreate(i));
            }
        }
        if let Some(ref items) = self.record_deletes {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::RecordDelete(i));
            }
        }
        if let Some(ref items) = self.record_lookups {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::RecordLookup(i));
            }
        }
        if let Some(ref items) = self.record_rollbacks {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::RecordRollback(i));
            }
        }
        if let Some(ref items) = self.record_updates {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::RecordUpdate(i));
            }
        }
        if let Some(ref items) = self.screens {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Screen(i));
            }
        }
        if let Some(ref items) = self.steps {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Step(i));
            }
        }
        if let Some(ref items) = self.subflows {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Subflow(i));
            }
        }
        if let Some(ref items) = self.transforms {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Transform(i));
            }
        }
        if let Some(ref items) = self.waits {
            for (i, item) in items.iter().enumerate() {
                node_map.insert(item.name.clone(), FlowNodeKind::Wait(i));
            }
        }

        ProcessedFlow {
            flow: self,
            node_map,
            visited: HashSet::new(),
        }
    }
}
