use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowScreenFieldType {
    ComponentChoice,
    ComponentInput,
    ComponentInstance,
    DisplayText,
    DropdownBox,
    InputField,
    LargeTextArea,
    MultiSelectCheckboxes,
    MultiSelectPicklist,
    ObjectProvided,
    PasswordField,
    RadioButtons,
    Region,
    RegionContainer,
}

impl Serialize for FlowScreenFieldType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::ComponentChoice => "ComponentChoice",
            Self::ComponentInput => "ComponentInput",
            Self::ComponentInstance => "ComponentInstance",
            Self::DisplayText => "DisplayText",
            Self::DropdownBox => "DropdownBox",
            Self::InputField => "InputField",
            Self::LargeTextArea => "LargeTextArea",
            Self::MultiSelectCheckboxes => "MultiSelectCheckboxes",
            Self::MultiSelectPicklist => "MultiSelectPicklist",
            Self::ObjectProvided => "ObjectProvided",
            Self::PasswordField => "PasswordField",
            Self::RadioButtons => "RadioButtons",
            Self::Region => "Region",
            Self::RegionContainer => "RegionContainer",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowScreenFieldType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "ComponentChoice" => Ok(Self::ComponentChoice),
            "ComponentInput" => Ok(Self::ComponentInput),
            "ComponentInstance" => Ok(Self::ComponentInstance),
            "DisplayText" => Ok(Self::DisplayText),
            "DropdownBox" => Ok(Self::DropdownBox),
            "InputField" => Ok(Self::InputField),
            "LargeTextArea" => Ok(Self::LargeTextArea),
            "MultiSelectCheckboxes" => Ok(Self::MultiSelectCheckboxes),
            "MultiSelectPicklist" => Ok(Self::MultiSelectPicklist),
            "ObjectProvided" => Ok(Self::ObjectProvided),
            "PasswordField" => Ok(Self::PasswordField),
            "RadioButtons" => Ok(Self::RadioButtons),
            "Region" => Ok(Self::Region),
            "RegionContainer" => Ok(Self::RegionContainer),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowScreenFieldType variant: {}",
                other
            ))),
        }
    }
}
