use crate::schema::flow_definition::structs::LoopIterationData;
use super::{CodegenContext, FlowNodeKind, ProcessedFlow};

/// The type of Apex artifact a flow generates.
#[derive(Debug, Clone, PartialEq)]
pub enum CodegenOutput {
    Class { name: String, content: String },
    Trigger { name: String, content: String },
}

/// Unified entry point: generates the appropriate Apex artifact for a flow.
///
/// Record-triggered flows produce a trigger; all others produce a class.
pub fn generate(processed: &mut ProcessedFlow<'_>) -> CodegenOutput {
    let flow = processed.flow;
    let name = flow.full_name.clone().unwrap_or_else(|| flow.label.as_ref().unwrap().replace(" ", ""));
    let content = generate_content(processed, &name);

    if flow.start.is_trigger() {
        CodegenOutput::Trigger { name, content }
    } else {
        CodegenOutput::Class { name, content }
    }
}

fn generate_content(processed: &mut ProcessedFlow<'_>, name: &str) -> String {
    let flow = processed.flow;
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
            ctx.is_collection.insert(v.name.clone(), v.is_collection.unwrap_or(false));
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

    // Trigger body: wrap in for loop over trigger records, with entry condition guard
    if let Some(loop_line) = flow.start.trigger_loop() {
        result.push_str(&ctx.indented_line(&loop_line));
        ctx.indent();

        if let Some(condition) = flow.start.entry_condition() {
            result.push_str(&ctx.indented_line(&format!("if ({}) {{", condition)));
            ctx.indent();
        }
    }

    // Flow execution body via graph traversal
    result.push_str(&generate_body(processed, &mut ctx));

    if flow.start.is_trigger() {
        if flow.start.entry_condition().is_some() {
            ctx.dedent();
            result.push_str(&ctx.indented_line("}"));
        }
        ctx.dedent();
        result.push_str(&ctx.indented_line("}"));
    }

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

/// Generates the flow execution body by walking the node graph.
fn generate_body(processed: &mut ProcessedFlow<'_>, ctx: &mut CodegenContext) -> String {
    let start_name = processed.start().to_string();
    traverse_node(processed, &start_name, ctx)
}

/// Recursively traverses a node and its successors, accumulating Apex code.
fn traverse_node(processed: &mut ProcessedFlow<'_>, name: &str, ctx: &mut CodegenContext) -> String {
    let kind = match processed.get_kind(name) {
        Some(k) => k,
        None => return String::new(),
    };

    let mut result = String::new();

    match kind {
        FlowNodeKind::Decision(_) => {
            let (code, convergence) = handle_decision(processed, name, ctx);
            result.push_str(&code);
            if let Some(ref conv) = convergence {
                if !processed.visited.contains(conv.as_str()) {
                    result.push_str(&traverse_node(processed, conv, ctx));
                }
            }
        }
        FlowNodeKind::Loop(i) => {
            let iter_data = {
                let flow = processed.flow;
                let loop_node = &flow.loops.as_ref().unwrap()[i];
                loop_node.iteration_data()
            };
            result.push_str(&generate_loop(processed, iter_data, ctx));
        }
        _ => {
            if !processed.visited.contains(name) {
                let code = node_apex(processed, name, kind, ctx);
                if !code.is_empty() {
                    result.push_str(&code);
                }
                if let Some(next) = processed.next(name) {
                    result.push_str(&traverse_node(processed, &next, ctx));
                }
            }
        }
    }

    result
}

/// Generates Apex code for a sequential (non-branching) node.
fn node_apex(
    processed: &mut ProcessedFlow<'_>,
    name: &str,
    kind: FlowNodeKind,
    ctx: &CodegenContext,
) -> String {
    let flow = processed.flow;

    let raw = match kind {
        FlowNodeKind::Start => None,
        FlowNodeKind::ActionCall(i) => match &flow.action_calls {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::ApexPluginCall(i) => match &flow.apex_plugin_calls {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::Assignment(i) => match &flow.assignments {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(ctx), name)),
            None => None,
        },
        FlowNodeKind::CollectionProcessor(i) => match &flow.collection_processors {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::CustomError(i) => match &flow.custom_errors {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::RecordCreate(i) => match &flow.record_creates {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::RecordDelete(i) => match &flow.record_deletes {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::RecordLookup(i) => match &flow.record_lookups {
            Some(items) => items.get(i).map(|item| item.to_apex()),
            None => None,
        },
        FlowNodeKind::RecordRollback(i) => match &flow.record_rollbacks {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::RecordUpdate(i) => match &flow.record_updates {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::Subflow(i) => match &flow.subflows {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::Transform(i) => match &flow.transforms {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        FlowNodeKind::Wait(i) => match &flow.waits {
            Some(items) => items.get(i).map(|item| try_to_apex(&|| item.to_apex(), name)),
            None => None,
        },
        _ => None,
    };

    match raw {
        Some(text) if text.is_empty() => String::new(),
        Some(text) => ctx.indented_block(&text),
        None if matches!(kind, FlowNodeKind::Start) => String::new(),
        None => ctx.indented_line(&format!("// TODO: {}", name)),
    }
}

/// Calls a `to_apex()` fn, catching panics from `todo!()` implementations.
fn try_to_apex<F>(f: &F, name: &str) -> String
where
    F: Fn() -> String,
{
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .unwrap_or_else(|_| format!("// TODO: {}", name))
}

/// Handles a decision node: generates if/else-if/else with branch bodies that
/// stop at the convergence point, then returns the convergence for later traversal.
/// Returns (generated_code, Option<convergence_name>).
fn handle_decision(
    processed: &mut ProcessedFlow<'_>,
    decision_name: &str,
    ctx: &mut CodegenContext,
) -> (String, Option<String>) {
    let branches = processed.get_decision_branches(decision_name);
    let convergence = processed.find_decision_convergence(decision_name);

    if branches.is_empty() {
        return (String::new(), convergence);
    }

    // Look up the decision struct to access rules for condition expressions
    let decision = match processed.node_map.get(decision_name) {
        Some(FlowNodeKind::Decision(i)) => {
            processed.flow.decisions.as_ref().and_then(|d| d.get(*i))
        }
        _ => None,
    };

    let mut result = String::new();

    for (i, (rule_name, target, is_default)) in branches.iter().enumerate() {
        // Use the rule's real condition expression, fall back to placeholder
        let condition = if *is_default {
            None
        } else {
            decision
                .and_then(|d| d.rules.get(i))
                .map(|r| r.to_apex())
                .or_else(|| Some(format!("/* {} */", rule_name)))
        };

        if *is_default {
            result.push_str(&ctx.indented_line("} else {"));
        } else if i == 0 {
            let cond = condition.as_deref().unwrap_or("true");
            result.push_str(&ctx.indented_line(&format!("if ({}) {{", cond)));
        } else {
            let cond = condition.as_deref().unwrap_or("true");
            result.push_str(&ctx.indented_line(&format!("}} else if ({}) {{", cond)));
        }

        ctx.indent();

        if target.is_empty() {
            // No target — terminal branch, nothing to generate
        } else if convergence.as_ref().is_some_and(|c| c == target.as_str()) {
            // Target IS the convergence — empty body, falls through
        } else if processed.is_branching(target) {
            // Sub-decision: recursively handle
            let (sub_code, sub_conv) = handle_decision(processed, target, ctx);
            result.push_str(&sub_code);
            // If sub-decision converges at a different point than parent,
            // traverse from sub_conv toward parent_conv
            if let (Some(sc), Some(pc)) = (&sub_conv, convergence.as_ref()) {
                if sc != pc {
                    result.push_str(&traverse_until(processed, sc, Some(pc), ctx));
                }
            } else if let Some(sc) = sub_conv {
                // Sub has convergence, parent doesn't — traverse to end
                result.push_str(&traverse_until(processed, &sc, None, ctx));
            }
        } else {
            // Sequential branch: traverse from target until convergence
            result.push_str(&traverse_until(
                processed,
                target,
                convergence.as_deref(),
                ctx,
            ));
        }

        ctx.dedent();
    }

    result.push_str(&ctx.indented_line("}"));
    (result, convergence)
}

/// Traverses a sequential chain of nodes from `start` until `stop` (exclusive),
/// generating Apex code for each. If a terminal node is reached before `stop`,
/// emits a `return;`. Does NOT track visited state.
fn traverse_until(
    processed: &mut ProcessedFlow<'_>,
    start: &str,
    stop: Option<&str>,
    ctx: &mut CodegenContext,
) -> String {
    let mut result = String::new();
    let mut current = start.to_string();

    loop {
        // Stop before the convergence point
        if stop.is_some_and(|s| s == current.as_str()) {
            break;
        }

        // Look up the current node
        let kind = match processed.get_kind(&current) {
            Some(k) => k,
            None => {
                result.push_str(&ctx.indented_line(&format!("// TODO: {}", current)));
                break;
            }
        };

        // Handle sub-branching nodes encountered within a linear path
        if processed.is_branching(&current) {
            let (code, sub_conv) = handle_decision(processed, &current, ctx);
            result.push_str(&code);
            // If the sub-decision converges and it's not the outer stop,
            // continue traversing from the sub-convergence
            if let Some(sc) = sub_conv {
                if stop.is_none_or(|s| s != sc.as_str()) {
                    result.push_str(&traverse_until(processed, &sc, stop, ctx));
                }
            }
            break;
        }

        let code = node_apex(processed, &current, kind, ctx);
        if !code.is_empty() {
            result.push_str(&code);
        }

        // Check if this is a terminal node
        if processed.is_terminal(&current) {
            if stop.is_some() {
                result.push_str(&ctx.indented_line("return;"));
            }
            break;
        }

        // Move to the next sequential node
        let next = match processed.peek_next(&current) {
            Some(n) => n,
            None => break,
        };
        current = next;
    }

    result
}

/// Generates a for loop block for a loop node and recurses into the body, then continues past the exit.
fn generate_loop(
    processed: &mut ProcessedFlow<'_>,
    iter_data: LoopIterationData,
    ctx: &mut CodegenContext,
) -> String {
    let mut result = String::new();
    result.push_str(&ctx.indented_line(&format!(
        "// Loop: {}",
        iter_data.label
    )));
    result.push_str(&ctx.indented_line(&format!(
        "for (SObject {} : {}) {{",
        iter_data.item_var, iter_data.collection_ref
    )));

    ctx.indent();
    if let Some(ref body_target) = iter_data.body_target {
        result.push_str(&traverse_node(processed, body_target, ctx));
    }
    ctx.dedent();

    result.push_str(&ctx.indented_line("}"));

    // Continue after the loop at the exit connector
    if let Some(ref exit_target) = iter_data.exit_target {
        result.push_str(&traverse_node(processed, exit_target, ctx));
    }

    result
}
