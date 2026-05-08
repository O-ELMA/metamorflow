use super::{FlowConnector, FlowWaitEvent};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowWait {
    pub name: String,
    #[serde(rename = "defaultConnector")]
    pub default_connector: Option<FlowConnector>,
    #[serde(rename = "defaultConnectorLabel")]
    pub default_connector_label: Option<String>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "timeZoneId")]
    pub time_zone_id: Option<String>,
    #[serde(rename = "waitEvents")]
    pub wait_events: Option<Vec<FlowWaitEvent>>,
}

impl FlowWait {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
