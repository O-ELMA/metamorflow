use super::{flow_attribute::FlowAttribute, flow_connector::FlowConnector, flow_rule::FlowRule};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDecision {
    pub name: String,
    pub attributes: Option<Vec<FlowAttribute>>,
    #[serde(rename = "defaultConnector")]
    pub default_connector: Option<FlowConnector>,
    #[serde(rename = "defaultConnectorLabel")]
    pub default_connector_label: Option<String>,
    pub rules: Vec<FlowRule>,
}
