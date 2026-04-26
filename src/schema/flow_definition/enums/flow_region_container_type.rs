use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowRegionContainerType {
    SectionWithHeader,
    SectionWithoutHeader,
}

impl Serialize for FlowRegionContainerType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::SectionWithHeader => "SectionWithHeader",
            Self::SectionWithoutHeader => "SectionWithoutHeader",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowRegionContainerType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "SectionWithHeader" => Ok(Self::SectionWithHeader),
            "SectionWithoutHeader" => Ok(Self::SectionWithoutHeader),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowRegionContainerType variant: {}",
                other
            ))),
        }
    }
}
