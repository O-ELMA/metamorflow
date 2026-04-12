use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowScreenFieldInputsRevisited {
    ResetValues,
    UseStoredValues,
}

impl Serialize for FlowScreenFieldInputsRevisited {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::ResetValues => "ResetValues",
            Self::UseStoredValues => "UseStoredValues",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowScreenFieldInputsRevisited {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "ResetValues" => Ok(Self::ResetValues),
            "UseStoredValues" => Ok(Self::UseStoredValues),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowScreenFieldInputsRevisited variant: {}",
                other
            ))),
        }
    }
}
