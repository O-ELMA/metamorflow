use super::{
    FlowConnector,
    super::enums::{FlowScheduledPathOffsetUnit, FlowScheduledPathTimeSource, FlowScheduledPathType}
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScheduledPath {
    pub connector: Option<FlowConnector>,
    pub label: Option<String>,
    #[serde(rename = "maxBatchSize")]
    pub max_batch_size: Option<i32>,
    #[serde(rename = "offsetNumber")]
    pub offset_number: Option<i32>,
    #[serde(rename = "offsetUnit")]
    pub offset_unit: Option<FlowScheduledPathOffsetUnit>,
    #[serde(rename = "pathType")]
    pub path_type: Option<FlowScheduledPathType>,
    #[serde(rename = "recordField")]
    pub record_field: Option<String>,
    #[serde(rename = "timeSource")]
    pub time_source: Option<FlowScheduledPathTimeSource>,
}
