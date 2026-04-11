use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowWaitEventOutputParameter {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: Option<String>,
    pub name: Option<String>,
}
