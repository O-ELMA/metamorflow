use metamorflow::schema::{
    codegen::{CodegenOutput, generate},
    flow_definition::structs::Flow,
};
use serde_xml_rs::from_str;
use std::fs;

const FILE_PATH_1: &'static str = "test/flow.xml";
const FILE_PATH_2: &'static str = "test/subflow_calling.xml";
const FILE_PATH_3: &'static str = "test/autolaunched.xml";
const FILE_PATH_4: &'static str = "test/TBA.xml";

fn main() {
    let xml_content = fs::read_to_string(FILE_PATH_4).unwrap();
    let flow: Flow = from_str(&xml_content).unwrap_or_else(|e| panic!("{:?}", e));

    // if !flow.is_convertable() { return }
    // println!("Success:\n{:?}", flow);
    println!("________________________\n");
    let mut processed = flow.preprocess();

    match generate(&mut processed) {
        CodegenOutput::Class { name, content } => {
            println!("Apex Class ({}):\n{}", name, content);
        }
        CodegenOutput::Trigger { name, content } => {
            println!("Apex Trigger ({}):\n{}", name, content);
        }
    }
}
