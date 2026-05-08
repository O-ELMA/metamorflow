use super::{FlowApexPluginCallInputParameter, FlowApexPluginCallOutputParameter, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowApexPluginCall {
    pub name: String,
    #[serde(rename = "apexClass")]
    pub apex_class: String,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Vec<FlowApexPluginCallInputParameter>,
    #[serde(rename = "outputParameters")]
    pub output_parameters: Vec<FlowApexPluginCallOutputParameter>,
}

impl FlowApexPluginCall {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
