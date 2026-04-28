use super::{FlowAttribute, FlowCondition, FlowConnector};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowRule {
    pub name: String,
    pub attributes: Option<Vec<FlowAttribute>>,
    #[serde(rename = "conditionLogic")]
    pub condition_logic: Option<String>,
    pub conditions: Vec<FlowCondition>,
    pub connector: Option<FlowConnector>,
    #[serde(rename = "doesRequireRecordChangedToMeetCriteria")]
    pub does_require_record_changed_to_meet_criteria: Option<bool>,
    pub label: String,
}

impl FlowRule {
    pub fn to_apex(&self) -> String {
        if self.conditions.is_empty() {
            return "true".to_string();
        }

        let parts: Vec<String> = self.conditions.iter().map(|c| c.to_apex()).collect();

        if parts.len() == 1 {
            return parts[0].clone();
        }

        match self.condition_logic.as_deref() {
            Some("and") => parts
                .iter()
                .map(|p| format!("({})", p))
                .collect::<Vec<_>>()
                .join(" && "),
            Some("or") => parts
                .iter()
                .map(|p| format!("({})", p))
                .collect::<Vec<_>>()
                .join(" || "),
            Some(logic) => {
                // Numbered logic like "1 AND (2 OR 3)"
                let mut result = logic.to_string();
                // Replace in reverse order to avoid conflicts with multi-digit numbers
                for (i, part) in parts.iter().enumerate().rev() {
                    let num = (i + 1).to_string();
                    result = result.replace(&num, &format!("({})", part));
                }
                result.replace("AND", "&&").replace("OR", "||")
            }
            None => parts
                .iter()
                .map(|p| format!("({})", p))
                .collect::<Vec<_>>()
                .join(" && "),
        }
    }
}
