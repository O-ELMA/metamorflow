use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowElement {
    pub description: Option<String>,
    pub name: Option<String>,
}
