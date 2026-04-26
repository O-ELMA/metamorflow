use crate::schema::flow_definition::enums::FlowDataType;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CodegenContext {
    pub indent: usize,
    pub variables: HashMap<String, FlowDataType>,
    pub trigger_object: Option<String>,
    pub trigger_type: Option<crate::schema::flow_definition::enums::FlowTriggerType>,
}

impl CodegenContext {
    pub fn new() -> Self {
        Self {
            indent: 0,
            variables: HashMap::new(),
            trigger_object: None,
            trigger_type: None,
        }
    }

    pub fn indent(&mut self) {
        self.indent += 1;
    }

    pub fn dedent(&mut self) {
        if self.indent > 0 {
            self.indent -= 1;
        }
    }

    pub fn indented_line(&self, content: &str) -> String {
        format!("{}{}\n", "    ".repeat(self.indent), content)
    }
}

impl Default for CodegenContext {
    fn default() -> Self {
        Self::new()
    }
}
