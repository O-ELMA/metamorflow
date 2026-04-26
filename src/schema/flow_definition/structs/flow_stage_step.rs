use super::{
    FlowCondition, FlowStageStepAssignee, FlowStageStepEntryActionInputParameter,
    FlowStageStepEntryActionOutputParameter, FlowStageStepExitActionInputParameter,
    FlowStageStepExitActionOutputParameter, FlowStageStepInputParameter,
    FlowStageStepOutputConfigParam, FlowStageStepOutputParameter,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStep {
    #[serde(rename = "actionName")]
    pub action_name: String,
    #[serde(rename = "actionType")]
    pub action_type: String,
    pub assignees: Option<Vec<FlowStageStepAssignee>>,
    #[serde(rename = "canAssigneeEdit")]
    pub can_assignee_edit: Option<bool>,
    #[serde(rename = "debugSimulateStep")]
    pub debug_simulate_step: Option<bool>,
    #[serde(rename = "entryActionInputParameters")]
    pub entry_action_input_parameters: Option<Vec<FlowStageStepEntryActionInputParameter>>,
    #[serde(rename = "entryActionName")]
    pub entry_action_name: Option<String>,
    #[serde(rename = "entryActionOutputParameters")]
    pub entry_action_output_parameters: Option<Vec<FlowStageStepEntryActionOutputParameter>>,
    #[serde(rename = "entryActionType")]
    pub entry_action_type: Option<String>,
    #[serde(rename = "entryConditionLogic")]
    pub entry_condition_logic: Option<String>,
    #[serde(rename = "entryConditions")]
    pub entry_conditions: Option<Vec<FlowCondition>>,
    #[serde(rename = "exitActionInputParameters")]
    pub exit_action_input_parameters: Option<Vec<FlowStageStepExitActionInputParameter>>,
    #[serde(rename = "exitActionName")]
    pub exit_action_name: Option<String>,
    #[serde(rename = "exitActionOutputParameters")]
    pub exit_action_output_parameters: Option<Vec<FlowStageStepExitActionOutputParameter>>,
    #[serde(rename = "exitActionType")]
    pub exit_action_type: Option<String>,
    #[serde(rename = "exitConditionLogic")]
    pub exit_condition_logic: Option<String>,
    #[serde(rename = "exitConditions")]
    pub exit_conditions: Option<Vec<FlowCondition>>,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Option<Vec<FlowStageStepInputParameter>>,
    pub label: String,
    #[serde(rename = "outputConfigParams")]
    pub output_config_params: Option<Vec<FlowStageStepOutputConfigParam>>,
    #[serde(rename = "outputParameters")]
    pub output_parameters: Option<Vec<FlowStageStepOutputParameter>>,
    #[serde(rename = "requiresAsyncProcessing")]
    pub requires_async_processing: Option<bool>,
    #[serde(rename = "shouldLock")]
    pub should_lock: Option<bool>,
    #[serde(rename = "stepSubtype")]
    pub step_subtype: Option<String>,
}
