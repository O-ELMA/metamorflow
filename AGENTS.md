# AGENTS.md

## Project

**MetamorFlow** is a Rust library for parsing Salesforce Flow XML metadata files into valid Salesforce Apex Code. The project helps Salesforce Developers convert existing Salesforce Flows into Apex Classes, automating their job.

## Build & Run

```bash
cargo run
```

## Structure

- `src/lib.rs` — library entry, exports `pub mod schema`
- `src/main.rs` — dev harness; reads a test XML file, deserializes to `Flow`, calls `flow.preprocess()` and `generate(&mut processed)`
- `src/consts.rs` — Flow global variable → Apex mappings (`$Flow.CurrentDate` → `System.today()`, `$Record.` → `newRecord.`, etc.)
- `src/schema/mod.rs` — module declarations for `flow_definition` (with `enums` and `structs` submodules) and `codegen`
- `src/schema/flow_definition/structs/` — ~93 individual `flow_*.rs` files, one per Salesforce Flow metadata type
- `src/schema/flow_definition/enums/` — ~21 enum files (`FlowDataType`, `FlowTriggerType`, `FlowAssignmentOperator`, etc.)
- `src/schema/flow_definition/structs/flow.rs` — main `Flow` struct (the root parsed type); has `is_convertable()` and `preprocess()`
- `src/schema/codegen/flow_node_kind.rs` — `FlowNodeKind` enum + `ProcessedFlow` for graph traversal
- `src/schema/codegen/context.rs` — `CodegenContext` (indent, variable registry, collection tracking)
- `src/schema/codegen/apex_class.rs` — `CodegenOutput` enum + `generate()` entry point + graph traversal logic
- `src/schema/codegen/mod.rs` — re-exports `FlowNodeKind`, `ProcessedFlow`, `CodegenContext`, `CodegenOutput`, `generate`
- `test/*.xml` — sample Salesforce Flow XML fixtures (not Rust test files)

## Key Types

- **`Flow`** — the root deserialized struct; fields are `Option<Vec<T>>` for collection elements
- **`FlowNodeKind`** — enum with variants like `ActionCall(usize)`, `RecordLookup(usize)`, etc.; the index maps into the corresponding `Option<Vec<T>>` field
- **`ProcessedFlow`** — returned by `flow.preprocess()`; provides `start()`, `next(&str)`, `get_kind(&str)`, `is_terminal(&str)`, `peek_next(&str)`, `is_branching(&str)`, `get_decision_branches(&str)`, `find_decision_convergence(&str)`, `next_all(&str)`
- **`FlowNodeKind::connector()`** — returns the primary connector for a node (e.g., `default_connector` for Decision, `next_value_connector` for Loop, `connector` for Start/ActionCall); returns `None` for terminal nodes
- **`FlowNodeKind::connectors()`** — returns all connectors for a node (used by `next_all()`)
- **`CodegenOutput`** — enum with `Class { name, content }` and `Trigger { name, content }`; exactly one artifact per flow
- **`CodegenContext`** — tracks indent level, variable name→type map, and variable name→is_collection map

## Important Quirks

- **Edition 2024** — requires a recent nightly Rust toolchain. If `cargo` fails on edition, update the toolchain: `rustup update`
- **`FlowNodeKind` index assumption** — the index in each enum variant must be valid for its corresponding vector; no cross-type collision is possible but out-of-bounds is not guarded
- **`ProcessedFlow` visited tracking** — the `visited` set is cleared on each `start()` call; cycles within a single traversal pass will return `None` on the second visit to the same node
- **`ProcessedFlow::visited` is `pub(crate)`** — accessible within the crate for convergence checks in `apex_class.rs`
- **Only non-screen flows are "convertable"** — `Flow::is_convertable()` returns false for flows with screens or non-convertable process types; screen flows are not supported
- **`serde_xml_rs` naming** — struct fields use `#[serde(rename = "camelCase")]` to map Salesforce's XML camelCase to Rust snake_case
- **`try_to_apex()` panic catching** — `apex_class.rs` wraps unimplemented `to_apex()` calls in `std::panic::catch_unwind` so `todo!()` stubs emit `// TODO: nodeName` instead of crashing the generator
- **Graph traversal stops at convergence points** — `handle_decision()` uses `find_decision_convergence()` to stop branch bodies before shared merge nodes; `traverse_node()` then continues from the convergence point to avoid duplicate emission

## Dependencies

- `serde` + `serde_derive` for serialization/deserialization
- `serde-xml-rs` for XML parsing
- `thiserror` for error handling in the XML crate

No other tooling (no clippy, rustfmt, pre-commit, CI, workspace).

## Conventions

- Struct files are named `flow_<element_name>.rs` and live in `src/schema/flow_definition/structs/`
- Enum files are named `flow_<element_name>.rs` and live in `src/schema/flow_definition/enums/`
- The module re-export pattern in `schema/mod.rs` uses `pub mod flow_foo;` + `pub use flow_foo::Foo;`
- Test fixtures are in `test/*.xml` (plain XML, no Rust test harness)

## Code Style Preferences

- **Keep logic on the domain struct** — When a struct has domain knowledge (e.g., `FlowStart` knows whether it's a trigger or class), put the methods on that struct (`to_apex()`, `is_trigger()`, `entry_method()`). Don't duplicate that logic in a separate codegen module. The codegen module orchestrates; the structs own their behavior.
- **Prefer simple booleans over single-purpose enums** — Use `is_trigger() -> bool` instead of `artifact_kind() -> SomeEnum` when the enum only has two variants and the caller already has its own enum (`CodegenOutput`). Avoid creating types that merely mirror a boolean decision.
- **Single entry point, no convenience wrappers** — One `generate()` function is enough. Don't create parallel convenience functions (e.g., `generate_trigger()`) that just delegate to the main entry point. If the caller needs to discriminate, they match on the output enum.
- **Meaningful fallbacks, not generic defaults** — Use `unwrap_or("UndefinedSObject")` instead of `unwrap_or("SObject")`. Use `flow.label` as a name fallback instead of a hardcoded `"FlowName"`. Make it obvious when a value is a placeholder.
- **Don't duplicate context that structs already hold** — If `FlowStart` already knows `trigger_type` and `object`, don't copy those into `CodegenContext`. The context struct should only hold what the struct methods can't provide (indent level, variable registry, collection tracking).
- **`to_apex()` methods take parameters when needed** — `FlowStart::to_apex(&self, name)` takes the class/trigger name because the struct doesn't own it. `FlowAssignment::to_apex(&self, ctx)` takes `CodegenContext` because assignments need type info. `FlowRecordLookup::to_apex(&self)` needs no extra parameters. Don't force a no-arg signature if the struct doesn't have all the data.
- **No unnecessary `Default` impls** — Don't implement `Default` for structs that are always constructed via `::new()` or explicitly. Only add `Default` when there's a clear zero-value that callers would actually use.
- **Inline `todo!()` for unimplemented nodes** — Unimplemented `to_apex()` methods should contain `todo!()`. The `apex_class.rs::try_to_apex()` wrapper catches these panics and emits `// TODO: nodeName` as a placeholder in the generated Apex.
- **Use `Option<Vec<T>>` for optional collection elements** — All `Flow` struct fields that represent optional XML child collections use `Option<Vec<T>>` so that missing elements deserialize to `None`.

## Rules

- Write the code implementation only. Tests are UNWANTED.
- Each implementation of a `to_apex()` code generation should be implemented as part of the domain struct it belongs to (e.g., `FlowRecordCreate::to_apex()` lives in `flow_record_create.rs`), not in `apex_class.rs`.
- The `apex_class.rs` module orchestrates traversal and dispatches to struct `to_apex()` methods via `node_apex()`; it should not contain node-specific generation logic.
- When adding a new `to_apex()` implementation, ensure it is wrapped by `try_to_apex()` in `node_apex()` if it may panic (i.e., if it calls `todo!()` or uses `unwrap`). Already-complete implementations like `FlowRecordLookup::to_apex()` may be called directly.
- Do not add `Default` impls, convenience wrappers, or single-purpose enums unless there is a clear, repeated need.
