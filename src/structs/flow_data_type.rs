use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum FlowDataType {
    Apex,
    Boolean,
    Currency,
    Date,
    DateTime,
    Multipicklist,
    Number,
    Picklist,
    SObject,
    String,
    Time,
}
