use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowActionCallOutputParameter {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: String,
    pub name: String,
}
