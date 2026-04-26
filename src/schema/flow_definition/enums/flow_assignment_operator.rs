use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub enum FlowAssignmentOperator {
    Add,
    AddAtStart,
    AddItem,
    Assign,
    AssignCount,
    RemoveAfterFirst,
    RemoveAll,
    RemoveBeforeFirst,
    RemoveFirst,
    RemovePosition,
    RemoveUncommon,
    Subtract,
}

impl Serialize for FlowAssignmentOperator {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let s = match self {
            Self::Add => "Add",
            Self::AddAtStart => "AddAtStart",
            Self::AddItem => "AddItem",
            Self::Assign => "Assign",
            Self::AssignCount => "AssignCount",
            Self::RemoveAfterFirst => "RemoveAfterFirst",
            Self::RemoveAll => "RemoveAll",
            Self::RemoveBeforeFirst => "RemoveBeforeFirst",
            Self::RemoveFirst => "RemoveFirst",
            Self::RemovePosition => "RemovePosition",
            Self::RemoveUncommon => "RemoveUncommon",
            Self::Subtract => "Subtract",
        };
        serializer.serialize_str(s)
    }
}

impl<'de> Deserialize<'de> for FlowAssignmentOperator {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "Add" => Ok(Self::Add),
            "AddAtStart" => Ok(Self::AddAtStart),
            "AddItem" => Ok(Self::AddItem),
            "Assign" => Ok(Self::Assign),
            "AssignCount" => Ok(Self::AssignCount),
            "RemoveAfterFirst" => Ok(Self::RemoveAfterFirst),
            "RemoveAll" => Ok(Self::RemoveAll),
            "RemoveBeforeFirst" => Ok(Self::RemoveBeforeFirst),
            "RemoveFirst" => Ok(Self::RemoveFirst),
            "RemovePosition" => Ok(Self::RemovePosition),
            "RemoveUncommon" => Ok(Self::RemoveUncommon),
            "Subtract" => Ok(Self::Subtract),
            other => Err(serde::de::Error::custom(format!(
                "unknown FlowAssignmentOperator variant: {}",
                other
            ))),
        }
    }
}
