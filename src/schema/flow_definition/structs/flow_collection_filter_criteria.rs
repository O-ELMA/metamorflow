use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCollectionFilterCriteria {}

impl FlowCollectionFilterCriteria {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
