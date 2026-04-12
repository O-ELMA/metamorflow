use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowScheduledPathTimeSource {
    RecordField,
    RecordTriggerEvent,
}

impl Serialize for FlowScheduledPathTimeSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::RecordField => "RecordField",
            Self::RecordTriggerEvent => "RecordTriggerEvent",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowScheduledPathTimeSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "RecordField" => Ok(Self::RecordField),
            "RecordTriggerEvent" => Ok(Self::RecordTriggerEvent),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowScheduledPathTimeSource variant: {}",
                other
            ))),
        }
    }
}
