use super::{FlowElementReferenceOrValue, super::enums::FlowDataType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowVariable {
    pub name: String,
    #[serde(rename = "apexClass")]
    pub apex_class: Option<String>,
    #[serde(rename = "dataType")]
    pub data_type: FlowDataType,
    #[serde(rename = "isCollection")]
    pub is_collection: Option<bool>,
    #[serde(rename = "isInput")]
    pub is_input: Option<bool>,
    #[serde(rename = "isOutput")]
    pub is_output: Option<bool>,
    #[serde(rename = "objectType")]
    pub object_type: Option<String>,
    pub scale: Option<i32>,
    pub value: Option<FlowElementReferenceOrValue>,
}

impl FlowVariable {
    pub fn to_apex(self: &Self) -> String {
        let base_type = match self.data_type {
            FlowDataType::Apex => self
                .apex_class
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("Object"),
            FlowDataType::Boolean => "Boolean",
            FlowDataType::Currency => "Decimal",
            FlowDataType::Date => "Date",
            FlowDataType::DateTime => "DateTime",
            FlowDataType::Multipicklist => "List<String>",
            FlowDataType::Number => "Decimal",
            FlowDataType::Picklist => "String",
            FlowDataType::SObject => self
                .object_type
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("SObject"),
            FlowDataType::String => "String",
            FlowDataType::Time => "Time",
        };

        let is_collection = self.is_collection.unwrap_or(false);
        let is_list_type = base_type.starts_with("List<");

        let apex_type = if is_collection && !is_list_type {
            format!("List<{}>", base_type)
        } else {
            base_type.to_string()
        };

        let mut result = format!("{} {}", apex_type, self.name);

        let has_explicit_value = self.value.as_ref().map_or(false, |v| v.to_apex().is_some());

        if has_explicit_value {
            if let Some(ref value) = self.value {
                if let Some(initializer) = value.to_apex() {
                    result.push_str(&format!(" = {}", initializer));
                }
            }
        } else if is_collection || is_list_type {
            result.push_str(&format!(" = new List<{}>();", base_type));
        } else if matches!(self.data_type, FlowDataType::SObject) || matches!(self.data_type, FlowDataType::Apex) {
            result.push_str(&format!(" = new {}();", base_type));
        }

        if !result.ends_with(";") {
            result.push_str(";");
        };

        result
    }
}
