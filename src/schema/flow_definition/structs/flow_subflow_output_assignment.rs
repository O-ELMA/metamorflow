use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowSubflowOutputAssignment {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: String,
    pub name: String,
}
