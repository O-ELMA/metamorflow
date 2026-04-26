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
