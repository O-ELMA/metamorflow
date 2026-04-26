use super::{
    FlowCondition, FlowConnector, FlowStageStep, FlowStageStepExitActionInputParameter,
    FlowStageStepExitActionOutputParameter,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowOrchestratedStage {
    pub name: String,
    pub connector: Option<FlowConnector>,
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
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "runAsUser")]
    pub run_as_user: Option<bool>,
    #[serde(rename = "stageSteps")]
    pub stage_steps: Option<Vec<FlowStageStep>>,
}
