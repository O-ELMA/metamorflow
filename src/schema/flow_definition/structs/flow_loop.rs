use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowLoop {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignNextValueToReference")]
    pub assign_next_value_to_reference: Option<String>,
    #[serde(rename = "collectionReference")]
    pub collection_reference: Option<String>,
    #[serde(rename = "iterationOrder")]
    pub iteration_order: Option<String>,
    #[serde(rename = "nextValueConnector")]
    pub next_value_connector: Option<FlowConnector>,
    #[serde(rename = "noMoreValuesConnector")]
    pub no_more_values_connector: Option<FlowConnector>,
}

impl FlowLoop {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
