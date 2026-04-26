use crate::schema::flow_definition::structs::Flow;
use super::CodegenContext;

/// The type of Apex artifact a flow generates.
#[derive(Debug, Clone, PartialEq)]
pub enum CodegenOutput {
    Class { name: String, content: String },
    Trigger { name: String, content: String },
}

/// Unified entry point: generates the appropriate Apex artifact for a flow.
///
/// Record-triggered flows produce a trigger; all others produce a class.
/// The shell type is determined by `FlowStart::to_apex()` and `FlowStart::artifact_kind()`.
pub fn generate(flow: &Flow) -> CodegenOutput {
    let name = flow.full_name.clone().unwrap_or_else(|| flow.label.as_ref().unwrap().replace(" ", ""));
    let content = generate_content(flow, &name);

    if flow.start.is_trigger() {
        CodegenOutput::Trigger { name, content }
    } else {
        CodegenOutput::Class { name, content }
    }
}

fn generate_content(flow: &Flow, name: &str) -> String {
    let mut ctx = CodegenContext::new();

    // Collect input parameters and output entries from variables and constants
    let mut input_params: Vec<String> = Vec::new();
    let mut output_entries: Vec<String> = Vec::new();
    let mut has_output = false;

    if let Some(ref variables) = flow.variables {
        for v in variables {
            if v.is_input() {
                input_params.push(v.to_apex_argument());
            }
            if v.is_output() {
                output_entries.push(v.to_apex_output_put());
                has_output = true;
            }
        }
    }

    // Shell header: FlowStart::to_apex() decides class vs trigger
    let mut result = String::new();
    result.push_str(&flow.start.to_apex(name));
    result.push('\n');

    ctx.indent();

    // Constants
    if let Some(ref constants) = flow.constants {
        for c in constants {
            result.push_str(&ctx.indented_line(&c.to_apex()));
        }
    }

    // Text templates
    if let Some(ref text_templates) = flow.text_templates {
        for tt in text_templates {
            result.push_str(&ctx.indented_line(&tt.to_apex()));
        }
    }

    // Variables (excluding currentItem_ loop variables; input vars become method parameters)
    if let Some(ref variables) = flow.variables {
        for v in variables {
            if !v.name.contains("currentItem_") {
                ctx.variables.insert(v.name.clone(), v.data_type.clone());
                if !v.is_input() {
                    result.push_str(&ctx.indented_line(&v.to_apex()));
                }
            }
        }
    }

    // Entry point method: FlowStart::entry_method() decides the signature
    result.push('\n');
    result.push_str(&ctx.indented_line(&flow.start.entry_method(&input_params, has_output)));
    result.push_str(&ctx.indented_line("{"));
    ctx.indent();

    // If there are output variables, declare result map as the first line
    if has_output {
        result.push_str(&ctx.indented_line("Map<String, Object> result = new Map<String, Object>();"));
    }

    result.push_str(&ctx.indented_line("// Flow execution logic"));

    // If there are output variables, populate result map and return
    if has_output {
        for entry in &output_entries {
            result.push_str(&ctx.indented_line(entry));
        }
        result.push_str(&ctx.indented_line("return result;"));
    }

    ctx.dedent();
    result.push_str(&ctx.indented_line("}"));

    ctx.dedent();
    result.push_str("}\n");
    result
}