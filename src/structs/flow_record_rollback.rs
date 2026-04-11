use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordRollback {
    pub connector: Option<FlowConnector>,
}
