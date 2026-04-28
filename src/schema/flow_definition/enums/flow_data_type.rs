use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowDataType {
    Apex,
    Boolean,
    Currency,
    Date,
    DateTime,
    Multipicklist,
    Number,
    Picklist,
    SObject,
    String,
    Time,
}

impl Serialize for FlowDataType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Apex => "Apex",
            Self::Boolean => "Boolean",
            Self::Currency => "Currency",
            Self::Date => "Date",
            Self::DateTime => "DateTime",
            Self::Multipicklist => "Multipicklist",
            Self::Number => "Number",
            Self::Picklist => "Picklist",
            Self::SObject => "SObject",
            Self::String => "String",
            Self::Time => "Time",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowDataType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Apex" => Ok(Self::Apex),
            "Boolean" => Ok(Self::Boolean),
            "Currency" => Ok(Self::Currency),
            "Date" => Ok(Self::Date),
            "DateTime" => Ok(Self::DateTime),
            "Multipicklist" => Ok(Self::Multipicklist),
            "Number" => Ok(Self::Number),
            "Picklist" => Ok(Self::Picklist),
            "SObject" => Ok(Self::SObject),
            "String" => Ok(Self::String),
            "Time" => Ok(Self::Time),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowDataType variant: {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlowConstantDataType {
    Boolean,
    Currency,
    Date,
    Number,
    String,
    Time,
}

impl FlowConstantDataType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Boolean => "Boolean",
            Self::Currency => "Currency",
            Self::Date => "Date",
            Self::Number => "Number",
            Self::String => "String",
            Self::Time => "Time",
        }
    }
}

impl Serialize for FlowConstantDataType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.as_str())
    }
}

impl std::fmt::Display for FlowConstantDataType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Boolean => "Boolean",
            Self::Currency => "Currency",
            Self::Date => "Date",
            Self::Number => "Number",
            Self::String => "String",
            Self::Time => "Time",
        })
    }
}

impl<'de> Deserialize<'de> for FlowConstantDataType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Boolean" => Ok(Self::Boolean),
            "Currency" => Ok(Self::Currency),
            "Date" => Ok(Self::Date),
            "Number" => Ok(Self::Number),
            "String" => Ok(Self::String),
            "Time" => Ok(Self::Time),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowConstantDataType variant: {}",
                other
            ))),
        }
    }
}
