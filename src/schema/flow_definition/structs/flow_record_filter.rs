use super::{FlowElementReferenceOrValue, super::enums::FlowRecordFilterOperator};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordFilter {
    pub field: String,
    pub operator: FlowRecordFilterOperator,
    pub value: Option<FlowElementReferenceOrValue>,
}

impl FlowRecordFilter {
    /// Formats a `FlowElementReferenceOrValue` for use in a SOQL WHERE clause.
    /// Variable references get `:` prefix for inline SOQL bind variables.
    fn soql_value(value: &FlowElementReferenceOrValue) -> Option<String> {
        if let Some(ref v) = value.element_reference {
            Some(format!(":{}", v))
        } else {
            value.to_apex()
        }
    }

    /// Like `soql_value`, but wraps string literals with LIKE wildcard prefix/suffix.
    fn like_value(
        value: &FlowElementReferenceOrValue,
        prefix: &str,
        suffix: &str,
    ) -> Option<String> {
        if let Some(ref v) = value.element_reference {
            Some(format!(":{}", v))
        } else {
            value.to_apex().map(|s| {
                if s.starts_with('\'') && s.ends_with('\'') {
                    let inner = &s[1..s.len() - 1];
                    format!("'{}{}{}'", prefix, inner, suffix)
                } else {
                    s
                }
            })
        }
    }

    pub fn to_apex(&self) -> String {
        let field = &self.field;

        let val = match self.operator {
            FlowRecordFilterOperator::IsNull => None,
            FlowRecordFilterOperator::Contains => self
                .value
                .as_ref()
                .and_then(|v| Self::like_value(v, "%", "%")),
            FlowRecordFilterOperator::EndsWith => self
                .value
                .as_ref()
                .and_then(|v| Self::like_value(v, "%", "")),
            FlowRecordFilterOperator::StartsWith => self
                .value
                .as_ref()
                .and_then(|v| Self::like_value(v, "", "%")),
            _ => self.value.as_ref().and_then(Self::soql_value),
        };

        self.operator.to_apex(field, &val.unwrap_or_else(|| "null".to_string()))
    }
}
