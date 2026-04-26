use super::{FlowConnector, FlowInputFieldAssignment, FlowRecordFilter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordCreate {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignRecordIdToReference")]
    pub assign_record_id_to_reference: Option<String>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "doesUpsert")]
    pub does_upsert: Option<bool>,
    #[serde(rename = "doesUpsertAllOrNone")]
    pub does_upsert_all_or_none: Option<bool>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "filterLogic")]
    pub filter_logic: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "inputAssignments")]
    pub input_assignments: Option<Vec<FlowInputFieldAssignment>>,
    #[serde(rename = "inputReference")]
    pub input_reference: Option<String>,
    pub object: Option<String>,
    #[serde(rename = "operationMultMatchingRecords")]
    pub operation_mult_matching_records: Option<String>,
    #[serde(rename = "operationOneMatchingRecord")]
    pub operation_one_matching_record: Option<String>,
    #[serde(rename = "operationZeroMatchingRecords")]
    pub operation_zero_matching_records: Option<String>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
    #[serde(rename = "upsertExternalIdField")]
    pub upsert_external_id_field: Option<String>,
    #[serde(rename = "upsertStandardIdField")]
    pub upsert_standard_id_field: Option<String>,
}

impl FlowRecordCreate {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
