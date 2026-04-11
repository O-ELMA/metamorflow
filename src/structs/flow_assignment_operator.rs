use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum FlowAssignmentOperator {
    Add,
    AddAtStart,
    AddItem,
    Assign,
    AssignCount,
    RemoveAfterFirst,
    RemoveAll,
    RemoveBeforeFirst,
    RemoveFirst,
    RemovePosition,
    RemoveUncommon,
    Subtract,
}
