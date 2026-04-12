use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowTriggerType {
    Activation,
    AutomationEvent,
    Capability,
    DataCloudDataChange,
    DataGraphDataChange,
    EventDrivenJourney,
    ExternalSystemChange,
    PlatformEvent,
    RecordAfterSave,
    RecordBeforeDelete,
    RecordBeforeSave,
    Scheduled,
    ScheduledJourney,
}

impl Serialize for FlowTriggerType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Activation => "Activation",
            Self::AutomationEvent => "AutomationEvent",
            Self::Capability => "Capability",
            Self::DataCloudDataChange => "DataCloudDataChange",
            Self::DataGraphDataChange => "DataGraphDataChange",
            Self::EventDrivenJourney => "EventDrivenJourney",
            Self::ExternalSystemChange => "ExternalSystemChange",
            Self::PlatformEvent => "PlatformEvent",
            Self::RecordAfterSave => "RecordAfterSave",
            Self::RecordBeforeDelete => "RecordBeforeDelete",
            Self::RecordBeforeSave => "RecordBeforeSave",
            Self::Scheduled => "Scheduled",
            Self::ScheduledJourney => "ScheduledJourney",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowTriggerType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Activation" => Ok(Self::Activation),
            "AutomationEvent" => Ok(Self::AutomationEvent),
            "Capability" => Ok(Self::Capability),
            "DataCloudDataChange" => Ok(Self::DataCloudDataChange),
            "DataGraphDataChange" => Ok(Self::DataGraphDataChange),
            "EventDrivenJourney" => Ok(Self::EventDrivenJourney),
            "ExternalSystemChange" => Ok(Self::ExternalSystemChange),
            "PlatformEvent" => Ok(Self::PlatformEvent),
            "RecordAfterSave" => Ok(Self::RecordAfterSave),
            "RecordBeforeDelete" => Ok(Self::RecordBeforeDelete),
            "RecordBeforeSave" => Ok(Self::RecordBeforeSave),
            "Scheduled" => Ok(Self::Scheduled),
            "ScheduledJourney" => Ok(Self::ScheduledJourney),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowTriggerType variant: {}",
                other
            ))),
        }
    }
}
