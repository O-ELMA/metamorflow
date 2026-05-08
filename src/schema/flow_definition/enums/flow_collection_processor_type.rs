use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowCollectionProcessorType {
    FilterCollectionProcessor,
    RecommendationMapCollectionProcessor,
    SortCollectionProcessor,
}

impl Serialize for FlowCollectionProcessorType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::FilterCollectionProcessor => "FilterCollectionProcessor",
            Self::RecommendationMapCollectionProcessor => "RecommendationMapCollectionProcessor",
            Self::SortCollectionProcessor => "SortCollectionProcessor",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowCollectionProcessorType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "FilterCollectionProcessor" => Ok(Self::FilterCollectionProcessor),
            "RecommendationMapCollectionProcessor" => {
                Ok(Self::RecommendationMapCollectionProcessor)
            }
            "SortCollectionProcessor" => Ok(Self::SortCollectionProcessor),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowCollectionProcessorType variant: {}",
                other
            ))),
        }
    }
}
