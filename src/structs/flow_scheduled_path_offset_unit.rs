use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowScheduledPathOffsetUnit {
    Days,
    Hours,
    Minutes,
    Months,
}

impl Serialize for FlowScheduledPathOffsetUnit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Days => "Days",
            Self::Hours => "Hours",
            Self::Minutes => "Minutes",
            Self::Months => "Months",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowScheduledPathOffsetUnit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Days" => Ok(Self::Days),
            "Hours" => Ok(Self::Hours),
            "Minutes" => Ok(Self::Minutes),
            "Months" => Ok(Self::Months),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowScheduledPathOffsetUnit variant: {}",
                other
            ))),
        }
    }
}
