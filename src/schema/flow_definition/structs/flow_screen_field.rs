use super::{
    FlowDataTypeMapping, FlowElementReferenceOrValue, FlowInputValidationRule,
    FlowScreenFieldInputParameter, FlowScreenFieldOutputParameter, FlowScreenFieldStyleProperties, FlowVisibilityRule,
    super::enums::{FlowRegionContainerType, FlowScreenFieldInputsRevisited, FlowScreenFieldType,}
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowScreenField {
    pub name: String,
    #[serde(rename = "choiceReferences")]
    pub choice_references: Option<Vec<String>>,
    #[serde(rename = "dataType")]
    pub data_type: Option<String>,
    #[serde(rename = "dataTypeMappings")]
    pub data_type_mappings: Option<Vec<FlowDataTypeMapping>>,
    #[serde(rename = "defaultSelectedChoiceReference")]
    pub default_selected_choice_reference: Option<String>,
    #[serde(rename = "defaultValue")]
    pub default_value: Option<FlowElementReferenceOrValue>,
    #[serde(rename = "extensionName")]
    pub extension_name: Option<String>,
    pub fields: Option<Vec<FlowScreenField>>,
    #[serde(rename = "fieldText")]
    pub field_text: Option<String>,
    #[serde(rename = "fieldType")]
    pub field_type: FlowScreenFieldType,
    #[serde(rename = "helpText")]
    pub help_text: Option<String>,
    #[serde(rename = "inputParameters")]
    pub input_parameters: Option<Vec<FlowScreenFieldInputParameter>>,
    #[serde(rename = "inputsOnNextNavToAssocScrn")]
    pub inputs_on_next_nav_to_assoc_scrn: Option<FlowScreenFieldInputsRevisited>,
    #[serde(rename = "isRequired")]
    pub is_required: Option<bool>,
    #[serde(rename = "isVisible")]
    pub is_visible: Option<bool>,
    #[serde(rename = "objectFieldReference")]
    pub object_field_reference: Option<String>,
    #[serde(rename = "outputParameters")]
    pub output_parameters: Option<Vec<FlowScreenFieldOutputParameter>>,
    #[serde(rename = "regionContainerType")]
    pub region_container_type: Option<FlowRegionContainerType>,
    pub scale: Option<i32>,
    #[serde(rename = "sourceTemplateApiName")]
    pub source_template_api_name: Option<String>,
    #[serde(rename = "sourceTemplateProviderType")]
    pub source_template_provider_type: Option<String>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
    #[serde(rename = "styleProperties")]
    pub style_properties: Option<FlowScreenFieldStyleProperties>,
    #[serde(rename = "validationRule")]
    pub validation_rule: Option<FlowInputValidationRule>,
    #[serde(rename = "visibilityRule")]
    pub visibility_rule: Option<FlowVisibilityRule>,
}
