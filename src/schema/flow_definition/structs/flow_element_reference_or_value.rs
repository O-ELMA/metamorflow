use super::FlowInlineTransform;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowElementReferenceOrValue {
    #[serde(rename = "apexValue")]
    pub apex_value: Option<String>,
    #[serde(rename = "booleanValue")]
    pub boolean_value: Option<bool>,
    #[serde(rename = "complexValue")]
    pub complex_value: Option<String>,
    #[serde(rename = "complexValueType")]
    pub complex_value_type: Option<String>,
    #[serde(rename = "dateTimeValue")]
    pub date_time_value: Option<String>,
    #[serde(rename = "dateValue")]
    pub date_value: Option<String>,
    #[serde(rename = "timeValue")]
    pub time_value: Option<String>,
    #[serde(rename = "elementReference")]
    pub element_reference: Option<String>,
    #[serde(rename = "formulaDataType")]
    pub formula_data_type: Option<String>,
    #[serde(rename = "formulaExpression")]
    pub formula_expression: Option<String>,
    #[serde(rename = "numberValue")]
    pub number_value: Option<f64>,
    #[serde(rename = "setupReference")]
    pub setup_reference: Option<String>,
    #[serde(rename = "setupReferenceType")]
    pub setup_reference_type: Option<String>,
    #[serde(rename = "sobjectValue")]
    pub sobject_value: Option<String>,
    #[serde(rename = "stringValue")]
    pub string_value: Option<String>,
    pub transform: Option<FlowInlineTransform>,
    #[serde(rename = "transformValueReference")]
    pub transform_value_reference: Option<String>,
}

impl FlowElementReferenceOrValue {
    pub fn to_apex(&self) -> Option<String> {
        if let Some(ref v) = self.apex_value {
            return Some(v.clone());
        }
        if let Some(v) = self.boolean_value {
            return Some(v.to_string());
        }
        if let Some(ref v) = self.number_value {
            return Some(v.to_string());
        }
        if let Some(ref v) = self.string_value {
            return Some(format!("'{}'", v.replace('\'', "\\'")));
        }
        if let Some(ref v) = self.date_value {
            return Some(format!("Date.valueOf('{}')", v));
        }
        if let Some(ref v) = self.time_value {
            let parts: Vec<&str> = v.split(|c| c == ':' || c == '.').collect();
            if parts.len() >= 4 {
                let hour = parts[0];
                let minute = parts[1];
                let second = parts[2];
                let millis = parts[3].trim_end_matches('Z');
                return Some(format!(
                    "Time.newInstance({}, {}, {}, {})",
                    hour, minute, second, millis
                ));
            }
        }
        if let Some(ref v) = self.date_time_value {
            return Some(format!("DateTime.valueOf('{}')", v));
        }
        if let Some(ref v) = self.element_reference {
            return Some(v.clone());
        }
        if let Some(ref v) = self.sobject_value {
            return Some(v.clone());
        }
        if let Some(ref v) = self.complex_value {
            return Some(v.clone());
        }
        if let Some(ref v) = self.setup_reference {
            return Some(v.clone());
        }
        None
    }
}
