use super::{FlowElementReferenceOrValue, FlowStageStepAssigneeType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowStageStepAssignee {
    pub assignee: Option<FlowElementReferenceOrValue>,
    #[serde(rename = "assigneeType")]
    pub assignee_type: FlowStageStepAssigneeType,
}
