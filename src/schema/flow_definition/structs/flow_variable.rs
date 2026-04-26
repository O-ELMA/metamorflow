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
    pub fn is_input(&self) -> bool {
        self.is_input.unwrap_or(false)
    }

    pub fn is_output(&self) -> bool {
        self.is_output.unwrap_or(false)
    }

    fn base_type(&self) -> String {
        match self.data_type {
            FlowDataType::Apex => self
                .apex_class
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("Object")
                .to_string(),
            FlowDataType::Boolean => "Boolean".to_string(),
            FlowDataType::Currency => "Decimal".to_string(),
            FlowDataType::Date => "Date".to_string(),
            FlowDataType::DateTime => "DateTime".to_string(),
            FlowDataType::Multipicklist => "List<String>".to_string(),
            FlowDataType::Number => "Decimal".to_string(),
            FlowDataType::Picklist => "String".to_string(),
            FlowDataType::SObject => self
                .object_type
                .as_ref()
                .map(|s| s.as_str())
                .unwrap_or("UndefinedSObject")
                .to_string(),
            FlowDataType::String => "String".to_string(),
            FlowDataType::Time => "Time".to_string(),
        }
    }

    pub fn apex_type(&self) -> String {
        let base_type = self.base_type();
        let is_collection = self.is_collection.unwrap_or(false);
        let is_list_type = base_type.starts_with("List<");

        if is_collection && !is_list_type {
            format!("List<{}>", base_type)
        } else {
            base_type
        }
    }

    pub fn to_apex_argument(&self) -> String {
        format!("{} {}", self.apex_type(), self.name)
    }

    pub fn to_apex_output_put(&self) -> String {
        format!("result.put(\"{}\", {});", self.name, self.name)
    }

    pub fn to_apex(self: &Self) -> String {
        let apex_type = self.apex_type();
        let base_type = self.base_type();
        let mut result = format!("{} {}", apex_type, self.name);

        let has_explicit_value = self.value.as_ref().map_or(false, |v| v.to_apex().is_some());

        if has_explicit_value {
            if let Some(ref value) = self.value {
                if let Some(initializer) = value.to_apex() {
                    result.push_str(&format!(" = {}", initializer));
                }
            }
        } else if self.is_collection.unwrap_or(false) || apex_type.starts_with("List<") {
            result.push_str(&format!(" = new List<{}>();", base_type));
        } else if matches!(self.data_type, FlowDataType::SObject) || matches!(self.data_type, FlowDataType::Apex) {
            result.push_str(&format!(" = new {}();", apex_type));
        }

        if !result.ends_with(";") {
            result.push_str(";");
        };

        result
    }
}
