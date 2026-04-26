use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStepEntryActionOutputParameter {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: Option<String>,
    pub name: String,
}
