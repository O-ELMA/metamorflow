use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowRunInMode {
    DefaultMode,
    SystemModeWithSharing,
    SystemModeWithoutSharing,
}

impl Serialize for FlowRunInMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::DefaultMode => "DefaultMode",
            Self::SystemModeWithSharing => "SystemModeWithSharing",
            Self::SystemModeWithoutSharing => "SystemModeWithoutSharing",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowRunInMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "DefaultMode" => Ok(Self::DefaultMode),
            "SystemModeWithSharing" => Ok(Self::SystemModeWithSharing),
            "SystemModeWithoutSharing" => Ok(Self::SystemModeWithoutSharing),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowRunInMode variant: {}",
                other
            ))),
        }
    }
}
