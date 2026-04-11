use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStepEntryActionInputParameter {
    pub name: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
