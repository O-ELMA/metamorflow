use super::FlowElementReferenceOrValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordFilter {
    pub field: String,
    pub operator: String,
    pub value: Option<FlowElementReferenceOrValue>,
}
