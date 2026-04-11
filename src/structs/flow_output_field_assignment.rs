use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowOutputFieldAssignment {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: String,
    pub field: String,
}
