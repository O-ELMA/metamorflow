use super::{FlowCollectionMapItem, FlowCollectionSortOption, FlowCondition, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCollectionProcessor {
    pub name: String,
    #[serde(rename = "assignNextValueToReference")]
    pub assign_next_value_to_reference: Option<String>,
    #[serde(rename = "collectionProcessorType")]
    pub collection_processor_type: String,
    #[serde(rename = "collectionReference")]
    pub collection_reference: Option<String>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Option< Vec<FlowCondition>>,
    pub connector: Option<FlowConnector>,
    pub formula: Option<String>,
    pub limit: Option<i32>,
    #[serde(rename = "mapItems")]
    pub map_items: Option<Vec<FlowCollectionMapItem>>,
    #[serde(rename = "outputSObjectType")]
    pub output_sobject_type: Option<String>,
    #[serde(rename = "sortOptions")]
    pub sort_options: Option<Vec<FlowCollectionSortOption>>,
}

impl FlowCollectionProcessor {
    pub fn to_apex(self: &Self) -> String {
        todo!()
    }
}
