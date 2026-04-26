use super::{
    FlowActionCallInputParameter, FlowActionCallOutputParameter, FlowActionCallPath, FlowConnector,
    FlowDataTypeMapping,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowActionCall {
    pub name: String,
    pub label: String,
    #[serde(rename = "actionCallPaths")]
    pub action_call_paths: Option<Vec<FlowActionCallPath>>,
    #[serde(rename = "actionName")]
    pub action_name: String,
    #[serde(rename = "actionType")]
    pub action_type: String,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "dataTypeMappings")]
    pub data_type_mappings: Option<Vec<FlowDataTypeMapping>>,
    #[serde(rename = "einsteinDecidePath")]
    pub einstein_decide_path: Option<String>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "flowTransactionModel")]
    pub flow_transaction_model: String,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Vec<FlowActionCallInputParameter>,
    #[serde(rename = "isWaitUntilCompleted")]
    pub is_wait_until_completed: Option<bool>,
    #[serde(rename = "nameSegment")]
    pub name_segment: Option<String>,
    pub offset: Option<i32>,
    #[serde(rename = "offsetUnit")]
    pub offset_unit: Option<String>,
    #[serde(rename = "outputParameters")]
    pub output_parameters: Option<Vec<FlowActionCallOutputParameter>>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
    #[serde(rename = "timeoutConnector")]
    pub timeout_connector: Option<FlowConnector>,
    #[serde(rename = "timeoutPathUsage")]
    pub timeout_path_usage: Option<String>,
    #[serde(rename = "versionSegment")]
    pub version_segment: Option<i32>,
    #[serde(rename = "versionString")]
    pub version_string: Option<String>,
}

impl FlowActionCall {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
