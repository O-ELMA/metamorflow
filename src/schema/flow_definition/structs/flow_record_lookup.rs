use super::{
    super::enums::FlowRecordFilterOperator, FlowConnector, FlowElementReferenceOrValue,
    FlowOutputFieldAssignment, FlowRecordFilter, FlowRelatedRecordLookup,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRecordLookup {
    pub name: String,
    pub label: String,
    #[serde(rename = "assignNullValuesIfNoRecordsFound")]
    pub assign_null_values_if_no_records_found: Option<bool>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "faultConnector")]
    pub fault_connector: Option<FlowConnector>,
    #[serde(rename = "filterLogic")]
    pub filter_logic: Option<String>,
    pub filters: Option<Vec<FlowRecordFilter>>,
    #[serde(rename = "getFirstRecordOnly")]
    pub get_first_record_only: Option<bool>,
    pub limit: Option<FlowElementReferenceOrValue>,
    pub object: Option<String>,
    #[serde(rename = "outputAssignments")]
    pub output_assignments: Option<Vec<FlowOutputFieldAssignment>>,
    #[serde(rename = "outputReference")]
    pub output_reference: Option<String>,
    #[serde(rename = "queriedFields")]
    pub queried_fields: Option<Vec<String>>,
    #[serde(rename = "relatedRecords")]
    pub related_records: Option<Vec<FlowRelatedRecordLookup>>,
    #[serde(rename = "sortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "sortOrder")]
    pub sort_order: Option<String>,
    #[serde(rename = "storeOutputAutomatically")]
    pub store_output_automatically: Option<bool>,
}

impl FlowRecordLookup {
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

    /// Replaces filter number tokens in filter_logic with actual filter conditions.
    ///
    /// When `filter_logic` is just "and" or "or" (case-insensitive, no numbers),
    /// all filters are joined with that operator.
    /// When it contains numbered tokens (e.g., "1 AND 2"), each number is replaced
    /// by the corresponding 1-indexed filter condition.
    /// Replacement runs from longest to shortest to avoid partial matches
    /// (e.g., "12" before "1").
    fn apply_filter_logic(logic: &str, filter_parts: &[String]) -> String {
        match logic.to_lowercase().as_str() {
            "and" => filter_parts.join(" AND "),
            "or" => filter_parts.join(" OR "),
            _ => {
                let mut result = logic.to_string();
                let mut indices: Vec<usize> = (1..=filter_parts.len()).collect();
                indices.sort_by(|a, b| b.cmp(a));
                for n in indices {
                    result = result.replace(&n.to_string(), &filter_parts[n - 1]);
                }
                result
            }
        }
    }

    /// Formats a single `FlowRecordFilter` as a SOQL WHERE condition.
    fn format_filter(filter: &FlowRecordFilter) -> String {
        let field = &filter.field;

        match filter.operator {
            FlowRecordFilterOperator::IsNull => {
                format!("{} = NULL", field)
            }
            FlowRecordFilterOperator::EqualTo => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} = {}", field, val)
            }
            FlowRecordFilterOperator::NotEqualTo => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} != {}", field, val)
            }
            FlowRecordFilterOperator::GreaterThan => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} > {}", field, val)
            }
            FlowRecordFilterOperator::GreaterThanOrEqualTo => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} >= {}", field, val)
            }
            FlowRecordFilterOperator::LessThan => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} < {}", field, val)
            }
            FlowRecordFilterOperator::LessThanOrEqualTo => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(Self::soql_value)
                    .unwrap_or_else(|| "null".to_string());
                format!("{} <= {}", field, val)
            }
            FlowRecordFilterOperator::Contains => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(|v| Self::like_value(v, "%", "%"))
                    .unwrap_or_else(|| "null".to_string());
                format!("{} LIKE {}", field, val)
            }
            FlowRecordFilterOperator::EndsWith => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(|v| Self::like_value(v, "%", ""))
                    .unwrap_or_else(|| "null".to_string());
                format!("{} LIKE {}", field, val)
            }
            FlowRecordFilterOperator::StartsWith => {
                let val = filter
                    .value
                    .as_ref()
                    .and_then(|v| Self::like_value(v, "", "%"))
                    .unwrap_or_else(|| "null".to_string());
                format!("{} LIKE {}", field, val)
            }
        }
    }

    /// Generates the Apex code for this record lookup as an inline SOQL query.
    ///
    /// Produces either a single-record assignment (when `get_first_record_only` is true):
    /// ```apex
    /// Account result = [SELECT Id, Name FROM Account WHERE Industry = 'Tech' LIMIT 1];
    /// ```
    /// Or a list assignment:
    /// ```apex
    /// List<Account> result = [SELECT Id, Name FROM Account WHERE Industry = 'Tech'];
    /// ```
    /// Output field assignments are appended as separate statements when present.
    pub fn to_apex(self: &Self) -> String {
        let object = self.object.as_deref().unwrap_or("UndefinedSObject");
        let var_name = self
            .output_reference
            .as_deref()
            .unwrap_or(&self.name);
        let is_single = self.get_first_record_only.unwrap_or(false);

        let fields = self
            .queried_fields
            .as_ref()
            .map(|f| f.join(", "))
            .unwrap_or_else(|| "Id".to_string());

        let mut soql = format!("SELECT {} FROM {}", fields, object);

        // WHERE clause
        if let Some(ref filters) = self.filters && !filters.is_empty() {
            let filter_parts: Vec<String> =
                filters.iter().map(Self::format_filter).collect();

            let where_part = if let Some(ref logic) = self.filter_logic {
                Self::apply_filter_logic(logic, &filter_parts)
            } else {
                filter_parts.join(" AND ")
            };

            soql.push_str(&format!(" WHERE {}", where_part));
        }

        // ORDER BY
        if let Some(ref sf) = self.sort_field {
            let order = self.sort_order.as_deref().unwrap_or("ASC");
            soql.push_str(&format!(" ORDER BY {} {}", sf, order));
        }

        // LIMIT
        if let Some(ref lim) = self.limit {
            if let Some(val) = lim.to_apex() {
                soql.push_str(&format!(" LIMIT {}", val));
            }
        } else if is_single {
            soql.push_str(" LIMIT 1");
        }

        // Assemble output
        let mut result: String = String::new();

        if is_single {
            result.push_str(&format!("{} {} = [{}];", object, var_name, soql));
        } else {
            result.push_str(&format!("List<{}> {} = [{}];", object, var_name, soql));
        }

        // Output field assignments (e.g., `targetVar = result.Field;`)
        if let Some(ref assignments) = self.output_assignments {
            for a in assignments {
                result
                    .push_str(&format!("\n{} = {}.{};", a.assign_to_reference, var_name, a.field));
            }
        }

        result
    }
}
