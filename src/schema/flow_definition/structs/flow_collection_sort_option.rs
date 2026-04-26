use super::super::enums::SortOrder;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCollectionSortOption {
    #[serde(rename = "doesPutEmptyStringAndNullFirst")]
    pub does_put_empty_string_and_null_first: Option<bool>,
    #[serde(rename = "sortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "sortOrder")]
    pub sort_order: Option<SortOrder>,
}
