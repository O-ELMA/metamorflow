# AGENTS.md

## Project

**MetamorFlow** is a Rust library for parsing Salesforce Flow XML metadata files into valid Salesforce Apex Code. The project helps Salesforce Developers convert existing Salesforce Flows into Apex Classes, automating their job.

## Build & Run

```bash
cargo run
```

## Structure

- `src/lib.rs` — library entry, exports `structs`
- `src/structs/` — ~100 individual `flow_*.rs` files, one per Salesforce Flow metadata type
- `src/structs/flow.rs` — main `Flow` struct (the root parsed type)
- `src/structs/flow_node_kind.rs` — `FlowNodeKind` enum + `ProcessedFlow` for graph traversal
- `src/structs/mod.rs` — module re-exports (use `super::*` pattern)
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
