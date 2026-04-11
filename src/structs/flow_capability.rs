use super::flow_capability_input::FlowCapabilityInput;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCapability {
    #[serde(rename = "capabilityName")]
    pub capability_name: Option<String>,
    pub inputs: Option<Vec<FlowCapabilityInput>>,
}
