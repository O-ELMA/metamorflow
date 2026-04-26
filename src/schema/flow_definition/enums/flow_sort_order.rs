use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum SortOrder {
    Asc,
    Desc,
}

impl Serialize for SortOrder {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Asc => "Asc",
            Self::Desc => "Desc",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for SortOrder {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Asc" => Ok(Self::Asc),
            "Desc" => Ok(Self::Desc),
            other => Err(serde::de::Error::custom(format!(
                "unknown SortOrder variant: {}",
                other
            ))),
        }
    }
}
