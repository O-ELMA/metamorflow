use super::{
    super::enums::{FlowCollectionProcessorType, FlowComparisonOperator, SortOrder},
    FlowCollectionMapItem, FlowCollectionSortOption, FlowCondition, FlowConnector,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowCollectionProcessor {
    pub name: String,
    #[serde(rename = "assignNextValueToReference")]
    pub assign_next_value_to_reference: Option<String>,
    #[serde(rename = "collectionProcessorType")]
    pub collection_processor_type: FlowCollectionProcessorType,
    #[serde(rename = "collectionReference")]
    pub collection_reference: Option<String>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Option<Vec<FlowCondition>>,
    pub connector: Option<FlowConnector>,
    pub formula: Option<String>,
    pub limit: Option<i32>,
    #[serde(rename = "mapItems")]
    pub map_items: Option<Vec<FlowCollectionMapItem>>,
    #[serde(rename = "outputSObjectType")]
    pub output_sobject_type: Option<String>,
    #[serde(rename = "sortOptions")]
    pub sort_options: Option<Vec<FlowCollectionSortOption>>,
}

impl FlowCollectionProcessor {
    pub fn to_apex(self: &Self) -> String {
        match self.collection_processor_type {
            FlowCollectionProcessorType::FilterCollectionProcessor => self.to_apex_filter(),
            FlowCollectionProcessorType::SortCollectionProcessor => self.to_apex_sort(),
            FlowCollectionProcessorType::RecommendationMapCollectionProcessor => format!(
                "// TODO: RecommendationMapCollectionProcessor not implemented for {}",
                self.name
            ),
        }
    }

    /// Generates Apex for a FilterCollectionProcessor.
    ///
    /// Produces a for-loop that iterates the source collection, evaluates
    /// filter conditions, and builds a filtered output list:
    /// ```apex
    /// List<SObject> __filtered_<name> = new List<SObject>();
    /// for (SObject <itemVar> : <collection>) {
    ///     if (<conditions>) {
    ///         __filtered_<name>.add(<itemVar>);
    ///     }
    /// }
    /// <collection> = __filtered_<name>;
    /// ```
    fn to_apex_filter(&self) -> String {
        let collection = self
            .collection_reference
            .as_deref()
            .unwrap_or("unknownCollection");
        let item_var = self
            .assign_next_value_to_reference
            .as_deref()
            .unwrap_or("currentItem");

        let filter_expr = self.build_filter_expression();
        let mut lines: Vec<String> = Vec::new();

        lines.push(format!(
            "List<SObject> __filtered_{} = new List<SObject>();",
            self.name
        ));
        lines.push(format!(
            "for (SObject {} : {}) {{",
            item_var, collection
        ));
        lines.push(format!("    if ({}) {{", filter_expr));
        lines.push(format!(
            "        __filtered_{}.add({});",
            self.name, item_var
        ));
        lines.push("    }".to_string());
        lines.push("}".to_string());
        lines.push(format!(
            "{} = __filtered_{};",
            collection, self.name
        ));

        lines.join("\n")
    }

    /// Builds the boolean filter expression from conditions, conditionLogic, or formula.
    fn build_filter_expression(&self) -> String {
        if let Some(ref conditions) = self.conditions {
            if !conditions.is_empty() {
                let parts: Vec<String> =
                    conditions.iter().map(|c| self.render_condition(c)).collect();

                if let Some(ref logic) = self.condition_logic {
                    return self.apply_condition_logic(logic, &parts);
                } else {
                    return parts.join(" && ");
                }
            }
        }

        if let Some(ref formula) = self.formula {
            return format!("/* formula: {} */ true", formula);
        }

        "true".to_string()
    }

    /// Renders a single FlowCondition into an Apex boolean expression.
    fn render_condition(&self, condition: &FlowCondition) -> String {
        let left = condition
            .left_value_reference
            .as_deref()
            .map(|s| self.format_field_ref(s))
            .unwrap_or_else(|| "null".to_string());

        match condition.operator {
            FlowComparisonOperator::IsNull => format!("{} == null", left),
            FlowComparisonOperator::IsEmpty | FlowComparisonOperator::IsBlank => {
                format!("String.isEmpty({})", left)
            }
            FlowComparisonOperator::Contains => {
                let rv = self.right_value_str(condition);
                format!("{}.contains({})", left, rv)
            }
            FlowComparisonOperator::StartsWith => {
                let rv = self.right_value_str(condition);
                format!("{}.startsWith({})", left, rv)
            }
            FlowComparisonOperator::EndsWith => {
                let rv = self.right_value_str(condition);
                format!("{}.endsWith({})", left, rv)
            }
            FlowComparisonOperator::EqualTo
            | FlowComparisonOperator::NotEqualTo
            | FlowComparisonOperator::GreaterThan
            | FlowComparisonOperator::GreaterThanOrEqualTo
            | FlowComparisonOperator::LessThan
            | FlowComparisonOperator::LessThanOrEqualTo => {
                let rv = self.right_value_str(condition);
                let op = Self::comparison_op(&condition.operator);
                format!("{} {} {}", left, op, rv)
            }
            _ => {
                let rv = self.right_value_str(condition);
                format!("/* {} {:?} {} */ true", left, condition.operator, rv)
            }
        }
    }

    /// Extracts the right-hand value of a condition as an Apex literal or reference.
    fn right_value_str(&self, condition: &FlowCondition) -> String {
        condition
            .right_value
            .as_ref()
            .and_then(|v| v.to_apex())
            .unwrap_or_else(|| "null".to_string())
    }

    /// Converts a reference like `varName.fieldName` to `varName.get('fieldName')`.
    fn format_field_ref(&self, reference: &str) -> String {
        if let Some(dot_pos) = reference.find('.') {
            let var_name = &reference[..dot_pos];
            let field = &reference[dot_pos + 1..];
            format!("{}.get('{}')", var_name, field)
        } else {
            reference.to_string()
        }
    }

    /// Maps a comparison operator to its Apex symbol.
    fn comparison_op(operator: &FlowComparisonOperator) -> &'static str {
        match operator {
            FlowComparisonOperator::EqualTo => "==",
            FlowComparisonOperator::NotEqualTo => "!=",
            FlowComparisonOperator::GreaterThan => ">",
            FlowComparisonOperator::GreaterThanOrEqualTo => ">=",
            FlowComparisonOperator::LessThan => "<",
            FlowComparisonOperator::LessThanOrEqualTo => "<=",
            _ => "==",
        }
    }

    /// Applies conditionLogic to join condition parts.
    ///
    /// When logic is "and" or "or" (case-insensitive), all parts are joined with
    /// `&&` or `||` respectively. When it contains numbered tokens (e.g., "1 AND 2"),
    /// each number is replaced by the corresponding 1-indexed condition.
    fn apply_condition_logic(&self, logic: &str, parts: &[String]) -> String {
        match logic.to_lowercase().as_str() {
            "and" => return parts.join(" && "),
            "or" => return parts.join(" || "),
            _ => {}
        }

        let mut result = logic
            .replace(" AND ", " && ")
            .replace(" and ", " && ")
            .replace(" OR ", " || ")
            .replace(" or ", " || ");

        let mut indices: Vec<usize> = (1..=parts.len()).collect();
        indices.sort_by(|a, b| b.cmp(a));
        for n in indices {
            result = result.replace(&n.to_string(), &parts[n - 1]);
        }

        format!("({})", result)
    }

    /// Generates Apex for a SortCollectionProcessor.
    ///
    /// For simple types (no sortField), uses `list.sort()` with optional
    /// descending reversal and limit truncation. For SObject fields, emits
    /// a TODO placeholder.
    fn to_apex_sort(&self) -> String {
        let collection = self
            .collection_reference
            .as_deref()
            .unwrap_or("unknownCollection");

        let sort_opt = self.sort_options.as_ref().and_then(|opts| opts.first());
        let sort_order = sort_opt.and_then(|o| o.sort_order.as_ref());
        let sort_field = sort_opt.and_then(|o| o.sort_field.as_deref());
        let nulls_first = sort_opt.and_then(|o| o.does_put_empty_string_and_null_first);

        let mut lines: Vec<String> = Vec::new();

        if let Some(field) = sort_field {
            let order_str = sort_order
                .map(|o| o.to_string())
                .unwrap_or_else(|| "ASC".to_string());
            lines.push(format!(
                "// TODO: Sort SObject collection {} by field '{}' {} (use Comparable)",
                collection, field, order_str
            ));
            lines.push(format!("{} = {}; // placeholder", collection, collection));
            return lines.join("\n");
        }

        // Simple type sort
        if nulls_first == Some(true) {
            lines.push("// Note: Apex List.sort() puts nulls first by default for ascending".to_string());
        }

        lines.push(format!("{}.sort();", collection));

        // Reverse for descending order
        if sort_order == Some(&SortOrder::Desc) {
            lines.push(format!(
                "List<SObject> __sorted_{} = new List<SObject>();",
                self.name
            ));
            lines.push(format!(
                "for (Integer __i_{0} = {1}.size() - 1; __i_{0} >= 0; __i_{0}--) {{",
                self.name, collection
            ));
            lines.push(format!(
                "    __sorted_{}.add({}[__i_{}]);",
                self.name, collection, self.name
            ));
            lines.push("}".to_string());
            lines.push(format!(
                "{} = __sorted_{};",
                collection, self.name
            ));
        }

        // Apply limit by truncating from the end
        if let Some(lim) = self.limit {
            if lim > 0 {
                lines.push(format!(
                    "while ({}.size() > {}) {{",
                    collection, lim
                ));
                lines.push(format!(
                    "    {}.remove({}.size() - 1);",
                    collection, collection
                ));
                lines.push("}".to_string());
            }
        }

        lines.join("\n")
    }
}
