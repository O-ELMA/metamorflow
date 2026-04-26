use super::FlowScreenTriggerHandler;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenTrigger {
    #[serde(rename = "eventName")]
    pub event_name: String,
    #[serde(rename = "eventSource")]
    pub event_source: String,
    pub handlers: Vec<FlowScreenTriggerHandler>,
}
