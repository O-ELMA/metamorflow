use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowActionCallPath {
    pub connector: Option<FlowConnector>,
    #[serde(rename = "pathName")]
    pub path_name: String,
}
