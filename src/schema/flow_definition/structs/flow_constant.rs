use super::{super::enums::FlowConstantDataType, FlowElementReferenceOrValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowConstant {
    pub name: String,
    #[serde(rename = "dataType")]
    pub data_type: FlowConstantDataType,
    pub value: Option<FlowElementReferenceOrValue>,
}

impl FlowConstant {
    pub fn to_apex(self: &Self) -> String {
        let type_str = self.data_type.to_string();
        let base_type = if type_str == "Currency" || type_str == "Number" {
            "Decimal"
        } else {
            &type_str
        };

        let initializer = self
            .value
            .as_ref()
            .and_then(|v| v.to_apex())
            .unwrap_or_default();

        format!("static final {} {} = {};", base_type, self.name, initializer)
    }
}
