use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordRollback {
    pub name: String,
    pub connector: Option<FlowConnector>,
}

impl FlowRecordRollback {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
