use super::{FlowElementReferenceOrValue, super::enums::FlowRecordFilterOperator};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordFilter {
    pub field: String,
    pub operator: FlowRecordFilterOperator,
    pub value: Option<FlowElementReferenceOrValue>,
}
