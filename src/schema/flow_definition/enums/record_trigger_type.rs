use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum RecordTriggerType {
    Create,
    Update,
    CreateAndUpdate,
    Delete,
    None,
}

impl Serialize for RecordTriggerType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Create => "Create",
            Self::Update => "Update",
            Self::CreateAndUpdate => "CreateAndUpdate",
            Self::Delete => "Delete",
            Self::None => "None",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for RecordTriggerType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Create" => Ok(Self::Create),
            "Update" => Ok(Self::Update),
            "CreateAndUpdate" => Ok(Self::CreateAndUpdate),
            "Delete" => Ok(Self::Delete),
            "None" => Ok(Self::None),
            other => Err(serde::de::Error::custom(format!(
                "unknown RecordTriggerType variant: {}",
                other
            ))),
        }
    }
}

impl RecordTriggerType {
    pub fn to_apex(&self) -> &'static [&'static str] {
        match self {
            Self::Create => &["insert"],
            Self::Update => &["update"],
            Self::CreateAndUpdate => &["insert", "update"],
            Self::Delete => &["delete"],
            Self::None => &[],
        }
    }
}
