use super::{
    FlowConnector, FlowElementReferenceOrValue, FlowOutputFieldAssignment, FlowRecordFilter,
    FlowRelatedRecordLookup,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordLookup {
    #[serde(rename = "assignNullValuesIfNoRecordsFound")]
    pub assign_null_values_if_no_records_found: Option<bool>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "filterLogic")]
    pub filter_logic: Option<String>,
    pub filters: Vec<FlowRecordFilter>,
    #[serde(rename = "getFirstRecordOnly")]
    pub get_first_record_only: Option<bool>,
    pub limit: Option<FlowElementReferenceOrValue>,
    pub object: Option<String>,
    #[serde(rename = "outputAssignments")]
    pub output_assignments: Vec<FlowOutputFieldAssignment>,
    #[serde(rename = "outputReference")]
    pub output_reference: Option<String>,
    #[serde(rename = "queriedFields")]
    pub queried_fields: Vec<String>,
    #[serde(rename = "relatedRecords")]
    pub related_records: Vec<FlowRelatedRecordLookup>,
    #[serde(rename = "sortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "sortOrder")]
    pub sort_order: Option<String>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
}
