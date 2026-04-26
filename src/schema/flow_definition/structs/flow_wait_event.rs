use super::{
    FlowCondition, FlowConnector, FlowRecordFilter, FlowWaitEventInputParameter,
    FlowWaitEventOutputParameter,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowWaitEvent {
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    #[serde(rename = "associatedElement")]
    pub associated_element: Option<String>,
    pub conditions: Option<Vec<FlowCondition>>,
    #[serde(rename = "automationEventName")]
    pub automation_event_name: Option<String>,
    #[serde(rename = "automationEventType")]
    pub automation_event_type: Option<String>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "eventType")]
    pub event_type: Option<String>,
    #[serde(rename = "extendUntil")]
    pub extend_until: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "filterlogic")]
    pub filterlogic: Option<String>,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Option<Vec<FlowWaitEventInputParameter>>,
    #[serde(rename = "interactionType")]
    pub interaction_type: Option<String>,
    pub label: Option<String>,
    pub object: Option<String>,
    pub offset: Option<i32>,
    #[serde(rename = "offsetUnit")]
    pub offset_unit: Option<String>,
    #[serde(rename = "outputParameters")]
    pub output_parameters: Option<Vec<FlowWaitEventOutputParameter>>,
    #[serde(rename = "recordTriggerType")]
    pub record_trigger_type: Option<String>,
}
