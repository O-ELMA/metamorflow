use super::{FlowAttribute, FlowConnector, FlowRule};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDecision {
    pub name: String,
    pub label: String,
    pub attributes: Option<Vec<FlowAttribute>>,
    #[serde(rename = "defaultConnector")]
    pub default_connector: FlowConnector,
    #[serde(rename = "defaultConnectorLabel")]
    pub default_connector_label: String,
    pub rules: Vec<FlowRule>,
}

/// A single branch in a decision: the rule that triggers it and where it goes.
#[derive(Debug, Clone)]
pub struct DecisionBranch {
    /// Rule label used for the condition comment (e.g., "This_one").
    pub rule_name: String,
    /// Target node name this branch flows into (empty if no connector).
    pub target: String,
    /// Whether this is the default (else) branch.
    pub is_default: bool,
}

impl FlowDecision {
    /// Returns all branches of this decision in order: rules first, then the default branch.
    pub fn branches(&self) -> Vec<DecisionBranch> {
        let mut branches: Vec<DecisionBranch> = Vec::new();

        for rule in &self.rules {
            let target = rule
                .connector
                .as_ref()
                .map(|c| c.target_reference.clone())
                .unwrap_or_default();
            branches.push(DecisionBranch {
                rule_name: rule.name.clone(),
                target,
                is_default: false,
            });
        }

        branches.push(DecisionBranch {
            rule_name: self.default_connector_label.clone(),
            target: self.default_connector.target_reference.clone(),
            is_default: true,
        });

        branches
    }

    pub fn to_apex(&self) -> String {
        let mut result = String::new();

        for (i, rule) in self.rules.iter().enumerate() {
            let condition = rule.to_apex();
            let target = rule
                .connector
                .as_ref()
                .map(|c| c.target_reference.as_str())
                .unwrap_or("");

            if i == 0 {
                result.push_str(&format!("if ({}) {{\n", condition));
            } else {
                result.push_str(&format!("}} else if ({}) {{\n", condition));
            }

            if target.is_empty() {
                result.push_str("    // terminal branch\n");
            } else {
                result.push_str(&format!("    // → {}\n", target));
            }
        }

        if self.rules.is_empty() {
            // Decision with no rules — just a passthrough default
            result.push_str(&format!(
                "// Decision '{}': unconditional → {}\n",
                self.name, self.default_connector.target_reference
            ));
        } else {
            let default_target = &self.default_connector.target_reference;
            result.push_str("} else {\n");
            result.push_str(&format!("    // → {}\n", default_target));
            result.push_str("}\n");
        }

        result
    }
}
