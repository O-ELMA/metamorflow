use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowEnvironment {
    Default,
    Offline,
    Slack,
}

impl Serialize for FlowEnvironment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Default => "Default",
            Self::Offline => "Offline",
            Self::Slack => "Slack",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowEnvironment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Default" => Ok(Self::Default),
            "Offline" => Ok(Self::Offline),
            "Slack" => Ok(Self::Slack),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowEnvironment variant: {}",
                other
            ))),
        }
    }
}
