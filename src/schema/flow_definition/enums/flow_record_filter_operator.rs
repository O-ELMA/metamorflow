use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowRecordFilterOperator {
    Contains,
    EndsWith,
    EqualTo,
    GreaterThan,
    GreaterThanOrEqualTo,
    IsNull,
    LessThan,
    LessThanOrEqualTo,
    NotEqualTo,
    StartsWith,
}

impl FlowRecordFilterOperator {
    /// Returns the SOQL comparison for this operator applied to a field and a
    /// pre-formatted value. The value should already be a SOQL-safe literal or
    /// bind variable reference.
    pub fn to_apex(&self, field: &str, formatted_value: &str) -> String {
        match self {
            Self::IsNull => format!("{} = NULL", field),
            Self::EqualTo => format!("{} = {}", field, formatted_value),
            Self::NotEqualTo => format!("{} != {}", field, formatted_value),
            Self::GreaterThan => format!("{} > {}", field, formatted_value),
            Self::GreaterThanOrEqualTo => format!("{} >= {}", field, formatted_value),
            Self::LessThan => format!("{} < {}", field, formatted_value),
            Self::LessThanOrEqualTo => format!("{} <= {}", field, formatted_value),
            Self::Contains | Self::EndsWith | Self::StartsWith => {
                format!("{} LIKE {}", field, formatted_value)
            }
        }
    }
}

impl Serialize for FlowRecordFilterOperator {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Contains => "Contains",
            Self::EndsWith => "EndsWith",
            Self::EqualTo => "EqualTo",
            Self::GreaterThan => "GreaterThan",
            Self::GreaterThanOrEqualTo => "GreaterThanOrEqualTo",
            Self::IsNull => "IsNull",
            Self::LessThan => "LessThan",
            Self::LessThanOrEqualTo => "LessThanOrEqualTo",
            Self::NotEqualTo => "NotEqualTo",
            Self::StartsWith => "StartsWith",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowRecordFilterOperator {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Contains" => Ok(Self::Contains),
            "EndsWith" => Ok(Self::EndsWith),
            "EqualTo" => Ok(Self::EqualTo),
            "GreaterThan" => Ok(Self::GreaterThan),
            "GreaterThanOrEqualTo" => Ok(Self::GreaterThanOrEqualTo),
            "IsNull" => Ok(Self::IsNull),
            "LessThan" => Ok(Self::LessThan),
            "LessThanOrEqualTo" => Ok(Self::LessThanOrEqualTo),
            "NotEqualTo" => Ok(Self::NotEqualTo),
            "StartsWith" => Ok(Self::StartsWith),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowRecordFilterOperator variant: {}",
                other
            ))),
        }
    }
}
