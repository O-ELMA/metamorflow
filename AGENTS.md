# AGENTS.md

## Project

**MetamorFlow** is a Rust library for parsing Salesforce Flow XML metadata files into valid Salesforce Apex Code. The project helps Salesforce Developers convert existing Salesforce Flows into Apex Classes, automating their job.

## Build & Run

```bash
cargo run
```

## Structure

- `src/lib.rs` — library entry, exports `schema`
- `src/schema/mod.rs` — module declarations for `flow_definition` and `codegen`
- `src/schema/flow_definition/structs/` — ~100 individual `flow_*.rs` files, one per Salesforce Flow metadata type
- `src/schema/flow_definition/enums/` — enum types (`FlowDataType`, `FlowTriggerType`, etc.)
- `src/schema/flow_definition/structs/flow.rs` — main `Flow` struct (the root parsed type)
- `src/schema/codegen/flow_node_kind.rs` — `FlowNodeKind` enum + `ProcessedFlow` for graph traversal
- `src/schema/codegen/context.rs` — `CodegenContext` (indent, variable registry)
- `src/schema/codegen/apex_class.rs` — `CodegenOutput` enum + `generate()` entry point
- `test/*.xml` — sample Salesforce Flow XML fixtures (not Rust test files)

## Key Types

- **`Flow`** — the root deserialized struct; fields are `Option<Vec<T>>` for collection elements
- **`FlowNodeKind`** — enum with variants like `ActionCall(usize)`, `RecordLookup(usize)`, etc.; the index maps into the corresponding `Option<Vec<T>>` field
- **`ProcessedFlow`** — returned by `flow.preprocess()`; provides `start()`, `next(&str)`, `get_kind(&str)`, `is_terminal(&str)`
- **`FlowNodeKind::connector()`** — returns the primary connector for a node (e.g., `default_connector` for Decision nodes, `next_value_connector` for Loop nodes); returns `None` for terminal nodes

## Important Quirks

- **Edition 2024** — requires a recent nightly Rust toolchain. If `cargo` fails on edition, update the toolchain: `rustup update`
- **`FlowNodeKind` index assumption** — the index in each enum variant must be valid for its corresponding vector; no cross-type collision is possible but out-of-bounds is not guarded
- **`ProcessedFlow` visited tracking** — the `visited` set is cleared on each `start()` call; cycles within a single traversal pass will return `None` on the second visit to the same node
- **Only non-screen flows are "convertable"** — `Flow::is_convertable()` returns false for flows with screens; screen flows are not supported
- **`serde_xml_rs` naming** — struct fields use `#[serde(rename = "camelCase")]` to map Salesforce's XML camelCase to Rust snake_case

## Dependencies

- `serde` + `serde_derive` for serialization/deserialization
- `serde-xml-rs` for XML parsing
- `thiserror` for error handling in the XML crate

No other tooling (no clippy, rustfmt, pre-commit, CI, workspace).

## Conventions

- Struct files are named `flow_<element_name>.rs` and live in `src/structs/`
- The module re-export pattern in `mod.rs` uses `pub use flow_foo::Foo`
- Test fixtures are in `test/*.xml` (plain XML, no Rust test harness)

## Code Style Preferences

- **Keep logic on the domain struct** — When a struct has domain knowledge (e.g., `FlowStart` knows whether it's a trigger or class), put the methods on that struct (`to_apex()`, `is_trigger()`, `entry_method()`). Don't duplicate that logic in a separate codegen module. The codegen module orchestrates; the structs own their behavior.
- **Prefer simple booleans over single-purpose enums** — Use `is_trigger() -> bool` instead of `artifact_kind() -> SomeEnum` when the enum only has two variants and the caller already has its own enum (`CodegenOutput`). Avoid creating types that merely mirror a boolean decision.
- **Single entry point, no convenience wrappers** — One `generate()` function is enough. Don't create parallel convenience functions (e.g., `generate_trigger()`) that just delegate to the main entry point. If the caller needs to discriminate, they match on the output enum.
- **Meaningful fallbacks, not generic defaults** — Use `unwrap_or("UndefinedSObject")` instead of `unwrap_or("SObject")`. Use `flow.label` as a name fallback instead of a hardcoded `"FlowName"`. Make it obvious when a value is a placeholder.
- **Don't duplicate context that structs already hold** — If `FlowStart` already knows `trigger_type` and `object`, don't copy those into `CodegenContext`. The context struct should only hold what the struct methods can't provide (indent level, variable registry).
- **`to_apex()` methods take parameters when needed** — `FlowStart::to_apex(&self, name)` takes the class/trigger name because the struct doesn't own it. Don't force a no-arg signature if the struct doesn't have all the data.
- **No unnecessary `Default` impls** — Don't implement `Default` for structs that are always constructed via `::new()` or explicitly. Only add `Default` when there's a clear zero-value that callers would actually use.

## Rules

- Write the code implementation only. Test are UNWANTED.
- Each implementation of a `to_apex()` code generation should be implemented as part of 