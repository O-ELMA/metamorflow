use super::{FlowElementReferenceOrValue, FlowRecordFilter};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRelatedRecordLookup {
    #[serde(rename = "filterLogic")]
    pub filter_logic: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "getFirstRecordOnly")]
    pub get_first_record_only: Option<bool>,
    pub limit: Option<FlowElementReferenceOrValue>,
    #[serde(rename = "queriedFields")]
    pub queried_fields: Option<Vec<String>>,
    #[serde(rename = "relatedObject")]
    pub related_object: Option<String>,
    #[serde(rename = "relatedRecords")]
    pub related_records: Option<Vec<FlowRelatedRecordLookup>>,
    #[serde(rename = "relationshipField")]
    pub relationship_field: Option<String>,
    #[serde(rename = "sortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "sortOrder")]
    pub sort_order: Option<String>,
}
