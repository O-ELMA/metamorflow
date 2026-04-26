use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStepExitActionInputParameter {
    pub name: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
