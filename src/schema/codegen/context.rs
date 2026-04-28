use crate::schema::flow_definition::enums::FlowDataType;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct CodegenContext {
    pub indent: usize,
    pub variables: HashMap<String, FlowDataType>,
    pub is_collection: HashMap<String, bool>,
}

impl CodegenContext {
    pub fn new() -> Self {
        Self {
            indent: 0,
            variables: HashMap::new(),
            is_collection: HashMap::new(),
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

    /// Indents all lines in a multi-line block of text.
    pub fn indented_block(&self, content: &str) -> String {
        let indent_str = "    ".repeat(self.indent);
        content
            .lines()
            .map(|line| format!("{}{}\n", indent_str, line))
            .collect::<String>()
    }
}

