use super::{FlowAttribute, FlowConnector, FlowRule};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDecision {
    pub name: String,
    pub label: String,
    pub attributes: Option<Vec<FlowAttribute>>,
    #[serde(rename = "defaultConnector")]
    pub default_connector: FlowConnector,
    #[serde(rename = "defaultConnectorLabel")]
    pub default_connector_label: String,
    pub rules: Vec<FlowRule>,
}

impl FlowDecision {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
