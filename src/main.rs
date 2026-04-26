use metamorflow::schema::{flow_definition::structs::Flow, codegen::ProcessedFlow};
use serde_xml_rs::from_str;
use std::fs;

const FILE_PATH_1: &'static str = "test/flow.xml";
const FILE_PATH_2: &'static str = "test/subflow_calling.xml";
const FILE_PATH_3: &'static str = "test/autolaunched.xml";
const FILE_PATH_4: &'static str = "test/TBA.xml";

fn main() {
    let xml_content = fs::read_to_string(FILE_PATH_1).unwrap();
    let flow: Flow = from_str(&xml_content).unwrap_or_else(|e| panic!("{:?}", e));

    // if !flow.is_convertable() { return }
    // println!("Success:\n{:?}", flow);
    println!("________________________\n");
    let mut class = String::new();

    flow.constants
        .clone()
        .unwrap_or_default()
        .iter()
        .for_each(|c| class.push_str(format!("{}\n", c.to_apex()).as_str()));
    flow.text_templates
        .clone()
        .unwrap_or_default()
        .iter()
        .for_each(|tt| class.push_str(format!("{}\n", tt.to_apex()).as_str()));

    flow.variables
        .clone()
        .unwrap_or_default()
        .iter()
        .filter(|v| !v.name.contains("currentItem_"))
        .for_each(|v| class.push_str(format!("{}\n", v.to_apex()).as_str()));

    println!("class :\n{:?}", class);
    println!("________________________\n");

    let mut processed = flow.preprocess();
    let start = processed.start().to_string();
    println!("Starting traversal from: {}\n", start);
    traverse_all_paths(&mut processed, &start, 0);
    println!("\n________________________\n");
}

fn traverse_all_paths(processed: &mut ProcessedFlow, node: &str, depth: usize) {
        let indent = "  ".repeat(depth);

        if !processed.is_branching(node) {
            println!("{}{}", indent, node);

            let next_nodes = processed.next_all(node);
            for next in next_nodes {
                traverse_all_paths(processed, &next, depth);
            }
        } else {
            println!("{}[Decision: {}]", indent, node);

            for (rule_name, target, is_default) in processed.get_decision_branches(node) {
                let branch_type = if is_default { "default" } else { "rule" };
                println!(
                    "{}  IF '{}' ({}) -> {}",
                    indent, rule_name, branch_type, target
                );

                traverse_all_paths(processed, &target, depth + 2);
            }
        }
    }