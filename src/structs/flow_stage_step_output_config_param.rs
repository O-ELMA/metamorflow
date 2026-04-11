use serde::{Deserialize, Serialize};

use super::FlowElementReferenceOrValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStepOutputConfigParam {
    pub name: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
