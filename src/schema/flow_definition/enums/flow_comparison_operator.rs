use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowComparisonOperator {
    Contains,
    EndsWith,
    EqualTo,
    GreaterThan,
    GreaterThanOrEqualTo,
    HasError,
    In,
    IsBlank,
    IsChanged,
    IsEmpty,
    IsNull,
    LessThan,
    LessThanOrEqualTo,
    NotEqualTo,
    StartsWith,
    WasSelected,
    WasVisited,
}

impl Serialize for FlowComparisonOperator {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Contains => "Contains",
            Self::EndsWith => "EndsWith",
            Self::EqualTo => "EqualTo",
            Self::GreaterThan => "GreaterThan",
            Self::GreaterThanOrEqualTo => "GreaterThanOrEqualTo",
            Self::HasError => "HasError",
            Self::In => "In",
            Self::IsBlank => "IsBlank",
            Self::IsChanged => "IsChanged",
            Self::IsEmpty => "IsEmpty",
            Self::IsNull => "IsNull",
            Self::LessThan => "LessThan",
            Self::LessThanOrEqualTo => "LessThanOrEqualTo",
            Self::NotEqualTo => "NotEqualTo",
            Self::StartsWith => "StartsWith",
            Self::WasSelected => "WasSelected",
            Self::WasVisited => "WasVisited",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowComparisonOperator {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Contains" => Ok(Self::Contains),
            "EndsWith" => Ok(Self::EndsWith),
            "EqualTo" => Ok(Self::EqualTo),
            "GreaterThan" => Ok(Self::GreaterThan),
            "GreaterThanOrEqualTo" => Ok(Self::GreaterThanOrEqualTo),
            "HasError" => Ok(Self::HasError),
            "In" => Ok(Self::In),
            "IsBlank" => Ok(Self::IsBlank),
            "IsChanged" => Ok(Self::IsChanged),
            "IsEmpty" => Ok(Self::IsEmpty),
            "IsNull" => Ok(Self::IsNull),
            "LessThan" => Ok(Self::LessThan),
            "LessThanOrEqualTo" => Ok(Self::LessThanOrEqualTo),
            "NotEqualTo" => Ok(Self::NotEqualTo),
            "StartsWith" => Ok(Self::StartsWith),
            "WasSelected" => Ok(Self::WasSelected),
            "WasVisited" => Ok(Self::WasVisited),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowComparisonOperator variant: {}",
                other
            ))),
        }
    }
}
