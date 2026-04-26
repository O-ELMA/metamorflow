use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowEntryType {
    AfterCompletion,
    Always,
    Never,
}

impl Serialize for FlowEntryType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::AfterCompletion => "AfterCompletion",
            Self::Always => "Always",
            Self::Never => "Never",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowEntryType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "AfterCompletion" => Ok(Self::AfterCompletion),
            "Always" => Ok(Self::Always),
            "Never" => Ok(Self::Never),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowEntryType variant: {}",
                other
            ))),
        }
    }
}
