use super::{super::enums::FlowAssignmentOperator, FlowElementReferenceOrValue};
use crate::schema::codegen::CodegenContext;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowAssignmentItem {
    #[serde(rename = "assignToReference")]
    pub assign_to_reference: String,
    pub operator: FlowAssignmentOperator,
    pub value: Option<FlowElementReferenceOrValue>,
}

impl FlowAssignmentItem {
    pub fn to_apex(&self, ctx: &CodegenContext) -> String {
        let value_str = self
            .value
            .as_ref()
            .and_then(|v| v.to_apex())
            .unwrap_or_else(|| "null".to_string());

        let value_is_collection = self
            .value
            .as_ref()
            .and_then(|v| v.element_reference.as_ref())
            .map(|ref_name| {
                ctx.is_collection
                    .get(ref_name.as_str())
                    .copied()
                    .unwrap_or(false)
            })
            .unwrap_or(false);

        let target_is_collection = ctx
            .is_collection
            .get(self.assign_to_reference.as_str())
            .copied()
            .unwrap_or(false);

        match self.operator {
            FlowAssignmentOperator::Assign => {
                format!("{} = {};", self.assign_to_reference, value_str)
            }
            FlowAssignmentOperator::Add => {
                if target_is_collection {
                    if value_is_collection {
                        format!("{}.addAll({});", self.assign_to_reference, value_str)
                    } else {
                        format!("{}.add({});", self.assign_to_reference, value_str)
                    }
                } else {
                    format!("{} += {};", self.assign_to_reference, value_str)
                }
            }
            FlowAssignmentOperator::Subtract => {
                format!("{} -= {};", self.assign_to_reference, value_str)
            }
            FlowAssignmentOperator::AddAtStart => {
                if value_is_collection {
                    format!(
                        "for (Integer _i = {1}.size() - 1; _i >= 0; _i--) {0}.add(0, {1}[_i]);",
                        self.assign_to_reference, value_str,
                    )
                } else {
                    format!("{}.add(0, {});", self.assign_to_reference, value_str)
                }
            }
            FlowAssignmentOperator::AddItem => {
                format!("{}.add({});", self.assign_to_reference, value_str)
            }
            FlowAssignmentOperator::AssignCount => {
                format!("{} = {}.size();", self.assign_to_reference, value_str)
            }
            FlowAssignmentOperator::RemoveFirst => {
                format!(
                    "Integer _idx = {0}.indexOf({1});\nif (_idx >= 0) {0}.remove(_idx);",
                    self.assign_to_reference, value_str,
                )
            }
            FlowAssignmentOperator::RemoveAll => {
                if value_is_collection {
                    format!(
                        "for (Integer _i = 0; _i < {1}.size(); _i++) {{\n    Integer _idx;\n    while ((_idx = {0}.indexOf({1}[_i])) >= 0) {0}.remove(_idx);\n}}",
                        self.assign_to_reference, value_str,
                    )
                } else {
                    format!(
                        "Integer _idx;\nwhile ((_idx = {0}.indexOf({1})) >= 0) {0}.remove(_idx);",
                        self.assign_to_reference, value_str,
                    )
                }
            }
            FlowAssignmentOperator::RemovePosition => {
                format!(
                    "if ({0}.size() > ({1}).intValue()) {0}.remove(({1}).intValue());",
                    self.assign_to_reference, value_str
                )
            }
            FlowAssignmentOperator::RemoveAfterFirst => {
                format!(
                    "Integer _idx = {0}.indexOf({1});\nif (_idx >= 0) while ({0}.size() > _idx + 1) {0}.remove({0}.size() - 1);",
                    self.assign_to_reference, value_str,
                )
            }
            FlowAssignmentOperator::RemoveBeforeFirst => {
                format!(
                    "Integer _idx = {0}.indexOf({1});\nif (_idx >= 0) for (Integer _i = 0; _i < _idx; _i++) {0}.remove(0);",
                    self.assign_to_reference, value_str,
                )
            }
            FlowAssignmentOperator::RemoveUncommon => {
                format!(
                    "for (Integer _i = {0}.size() - 1; _i >= 0; _i--) {{\n    if ({1}.indexOf({0}[_i]) < 0) {0}.remove(_i);\n}}",
                    self.assign_to_reference, value_str,
                )
            }
        }
    }
}
