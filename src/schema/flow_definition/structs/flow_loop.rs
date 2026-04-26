use super::FlowConnector;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowLoop {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignNextValueToReference")]
    pub assign_next_value_to_reference: Option<String>,
    #[serde(rename = "collectionReference")]
    pub collection_reference: Option<String>,
    #[serde(rename = "iterationOrder")]
    pub iteration_order: Option<String>,
    #[serde(rename = "nextValueConnector")]
    pub next_value_connector: Option<FlowConnector>,
    #[serde(rename = "noMoreValuesConnector")]
    pub no_more_values_connector: Option<FlowConnector>,
}

/// Data extracted from a FlowLoop for code generation.
#[derive(Debug, Clone)]
pub struct LoopIterationData {
    /// Reference to the collection being iterated (e.g., "caseList").
    pub collection_ref: String,
    /// Variable that receives the current item (e.g., "currentItem").
    pub item_var: String,
    /// Human-readable label for the comment.
    pub label: String,
    /// Target reference for the loop body entry point.
    pub body_target: Option<String>,
    /// Target reference for the exit point after the loop.
    pub exit_target: Option<String>,
}

impl FlowLoop {
    /// Returns iteration data needed for Apex code generation.
    pub fn iteration_data(&self) -> LoopIterationData {
        LoopIterationData {
            collection_ref: self
                .collection_reference
                .clone()
                .unwrap_or_else(|| "items".to_string()),
            item_var: self
                .assign_next_value_to_reference
                .clone()
                .unwrap_or_else(|| "item".to_string()),
            label: self.label.clone(),
            body_target: self
                .next_value_connector
                .as_ref()
                .map(|c| c.target_reference.clone()),
            exit_target: self
                .no_more_values_connector
                .as_ref()
                .map(|c| c.target_reference.clone()),
        }
    }
}
