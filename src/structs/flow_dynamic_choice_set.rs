use super::{FlowOutputFieldAssignment, FlowRecordFilter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDynamicChoiceSet {
    pub name: String,
    #[serde(rename = "collectionReference")]
    pub collection_reference: Option<String>,
    #[serde(rename = "dataType")]
    pub data_type: String,
    #[serde(rename = "displayField")]
    pub display_field: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    pub limit: Option<i32>,
    #[serde(rename = "outputAssignments")]
    pub output_assignments: Option<Vec<FlowOutputFieldAssignment>>,
    #[serde(rename = "picklistObject")]
    pub picklist_object: Option<String>,
    #[serde(rename = "sortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "sortOrder")]
    pub sort_order: Option<String>,
    #[serde(rename = "valueField")]
    pub value_field: Option<String>,
}
