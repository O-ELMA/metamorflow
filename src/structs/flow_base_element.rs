use super::flow_metadata_value::FlowMetadataValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowBaseElement {
    #[serde(rename = "processMetadataValues")]
    pub process_metadata_values: Vec<FlowMetadataValue>,
}
