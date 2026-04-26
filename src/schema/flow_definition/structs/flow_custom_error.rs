use super::{FlowConnector, FlowCustomErrorMessage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCustomError {
    pub name: String,
    pub description: Option<String>,
    pub connector: FlowConnector,
    #[serde(rename = "customErrorMessages")]
    pub custom_error_messages: Vec<FlowCustomErrorMessage>,
}

impl FlowCustomError {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
