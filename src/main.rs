use metamorflow::structs::Flow;
use serde_xml_rs::from_str;
use std::fs;

const FILE_PATH: &str = "test/subflow_calling.xml";

fn main() {
    let xml_content = fs::read_to_string(FILE_PATH).unwrap();
    let flow: Flow = from_str(&xml_content).unwrap_or_else(|e| panic!("{:?}", e));
    
    if !flow.is_convertable() { return }
    println!("Success:\n{:?}", flow);

    let mut processed = flow.preprocess();
    println!("Start element: {}", processed.start());

    let mut current = processed.start().to_string();
    while let Some(next) = processed.next(&current) {
        println!("  {} -> {}", current, next);
        current = next;
    }
    println!("  {} (terminal)", current);
}
