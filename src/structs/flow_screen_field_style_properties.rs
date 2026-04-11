use super::{FlowElementReferenceOrValue, FlowScreenStyleSetting};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenFieldStyleProperties {
    #[serde(rename = "styleSettings")]
    pub style_settings: Vec<FlowScreenStyleSetting>,
    pub width: FlowElementReferenceOrValue,
    #[serde(rename = "verticalAlignment")]
    pub vertical_alignment: FlowElementReferenceOrValue,
}
