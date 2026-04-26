use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowScheduledPathType {
    AsyncAfterCommit,
}

impl Serialize for FlowScheduledPathType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::AsyncAfterCommit => "AsyncAfterCommit",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowScheduledPathType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "AsyncAfterCommit" => Ok(Self::AsyncAfterCommit),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowScheduledPathType variant: {}",
                other
            ))),
        }
    }
}
