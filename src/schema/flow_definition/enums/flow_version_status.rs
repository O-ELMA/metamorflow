use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowVersionStatus {
    Active,
    Draft,
    Obsolete,
    InvalidDraft,
    UnderReview,
}

impl Serialize for FlowVersionStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Active => "Active",
            Self::Draft => "Draft",
            Self::Obsolete => "Obsolete",
            Self::InvalidDraft => "InvalidDraft",
            Self::UnderReview => "UnderReview",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowVersionStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Active" => Ok(Self::Active),
            "Draft" => Ok(Self::Draft),
            "Obsolete" => Ok(Self::Obsolete),
            "InvalidDraft" => Ok(Self::InvalidDraft),
            "UnderReview" => Ok(Self::UnderReview),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowVersionStatus variant: {}",
                other
            ))),
        }
    }
}
