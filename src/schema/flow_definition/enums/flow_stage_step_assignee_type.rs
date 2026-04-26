use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowStageStepAssigneeType {
    Group,
    Invalid,
    Queue,
    User,
}

impl Serialize for FlowStageStepAssigneeType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Group => "Group",
            Self::Invalid => "invalid",
            Self::Queue => "Queue",
            Self::User => "User",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowStageStepAssigneeType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Group" => Ok(Self::Group),
            "invalid" => Ok(Self::Invalid),
            "Queue" => Ok(Self::Queue),
            "User" => Ok(Self::User),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowStageStepAssigneeType variant: {}",
                other
            ))),
        }
    }
}
