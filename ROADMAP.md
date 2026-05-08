# MetamorFlow Implementation Roadmap

## Overview

MetamorFlow converts Salesforce Flow XML metadata into valid Apex code. The parsing layer (114 type definitions + graph traversal) and core codegen (shell, traversal, Assignment, Decision, Loop, RecordLookup, CustomError) are complete. CRUD operations and most advanced nodes remain as `todo!()` stubs.

## Current State

| Layer | Status |
|-------|--------|
| XML → Rust structs (serde) | ✅ Complete |
| Graph traversal (`ProcessedFlow`) | ✅ Complete |
| `Flow::is_convertable()` | ✅ Complete |
| `Flow::preprocess()` | ✅ Complete |
| Apex type mappings (`FlowDataType`, `FlowConstantDataType`) | ✅ Complete |
| Value literals (`FlowElementReferenceOrValue.to_apex()`) | ✅ Complete |
| Variable/Constant/TextTemplate declarations | ✅ Complete |
| `CodegenContext` (indent, variable registry, collection tracking) | ✅ Complete |
| Apex class/trigger shell generation | ✅ Complete |
| `FlowStart` → trigger/entry point dispatch | ✅ Complete |
| Graph traversal → linear code | ✅ Complete |
| `FlowAssignment` codegen | ✅ Complete |
| `FlowDecision` / `FlowRule` / `FlowCondition` codegen | ✅ Complete |
| `FlowLoop` codegen | ✅ Complete |
| `FlowRecordLookup` codegen | ✅ Complete |
| `FlowRecordCreate` / `FlowRecordUpdate` / `FlowRecordDelete` codegen | ❌ Stubbed (`todo!()`) |
| `FlowActionCall` / `FlowApexPluginCall` codegen | ❌ Stubbed (`todo!()`) |
| `FlowFormula` codegen | ❌ Stubbed (`todo!()`) |
| `FlowCollectionProcessor` codegen | 🟡 Partial (enum dispatch scaffolded; Filter/Sort handlers referenced but not implemented, RecommendationMap stubbed) |
| `FlowCustomError` codegen | ✅ Complete |
| `FlowSubflow` / `FlowTransform` / `FlowStep` / `FlowWait` / `FlowRecordRollback` / `FlowOrchestratedStage` | ❌ Stubbed (`todo!()`) |
| Fault handling (`try/catch` for `fault_connector`) | ❌ Not started |
| CLI / error handling | ❌ Not started |

## Architecture Decision: Codegen Module

**Problem**: `to_apex()` methods are scattered across 114 struct files with no shared context. Node codegen needs access to the full flow (e.g., resolving variable references, understanding trigger context).

**Decision**: A hybrid approach is used:
1. `src/schema/codegen/apex_class.rs` takes a `Flow` (via `ProcessedFlow`) and produces a complete Apex artifact (class or trigger)
2. `apex_class.rs::node_apex()` dispatches `FlowNodeKind` variants to `to_apex()` methods on the domain structs
3. Shared context (variable declarations, type info, indentation, collection tracking) lives in `CodegenContext`
4. The `to_apex()` methods on `FlowVariable`, `FlowConstant`, `FlowTextTemplate` remain for declaration generation
5. `FlowStart::to_apex()` owns the shell decision (class vs trigger), consistent with other flow components

**Key design**: A flow produces exactly ONE artifact — either a class OR a trigger, never both. `FlowStart::is_trigger()` determines which, and `FlowStart::to_apex(name)` returns the opening declaration line.

```
src/schema/
├── codegen/
│   ├── mod.rs              # Module exports
│   ├── context.rs          # CodegenContext (indent, variable registry, type map, is_collection)
│   ├── apex_class.rs       # Top-level generation: CodegenOutput enum + generate() + graph traversal
│   └── flow_node_kind.rs   # FlowNodeKind enum + ProcessedFlow (existing)
├── flow_definition/
│   ├── enums/
│   │   ├── flow_data_type.rs         # FlowDataType, FlowConstantDataType
│   │   ├── flow_collection_processor_type.rs  # FlowCollectionProcessorType enum
│   │   ├── flow_sort_order.rs        # SortOrder enum
│   │   ├── flow_trigger_type.rs
│   │   └── ... (other enums)
│   └── structs/              # Struct files with inline to_apex() methods
│       ├── flow_start.rs   # FlowStart::to_apex(), entry_method(), is_trigger()
│       ├── flow_assignment.rs      # ✅ Implemented
│       ├── flow_assignment_item.rs # ✅ Implemented (full operator support)
│       ├── flow_condition.rs       # ✅ Implemented
│       ├── flow_rule.rs            # ✅ Implemented
│       ├── flow_decision.rs        # ✅ Implemented (branches() + skeleton to_apex())
│       ├── flow_record_lookup.rs   # ✅ Implemented (SOQL generation)
│       ├── flow_record_update.rs   # ❌ todo!()
│       ├── flow_record_create.rs   # ❌ todo!()
│       ├── flow_record_delete.rs   # ❌ todo!()
│       ├── flow_custom_error.rs    # ✅ Implemented
│       ├── flow_collection_processor.rs # 🟡 Partial (enum dispatch only; Filter/Sort handlers missing)
│       ├── flow_action_call.rs     # ❌ todo!()
│       ├── flow_formula.rs         # ❌ todo!()
│       ├── flow_apex_plugin_call.rs # ❌ todo!()
│       ├── flow_subflow.rs         # ❌ todo!()
│       └── ... (other stubs)
├── consts.rs               # Flow global variable → Apex mappings (untracked)
└── main.rs                 # Dev harness; updated to use codegen module
```

## Phase 1: Foundation

### 1.1 CodegenContext ✅
Implemented in `src/schema/codegen/context.rs`. Tracks variable names/types, collection status, and indentation with `indent()`/`dedent()` helpers.

### 1.2 Apex Class Structure ✅
Implemented in `src/schema/codegen/apex_class.rs`. `generate()` is the unified entry point returning `CodegenOutput::Class` or `Trigger`, producing exactly one artifact per flow.

### 1.3 FlowStart → Apex Trigger/Entry Point ✅
Implemented in `src/schema/flow_definition/structs/flow_start.rs`. `to_apex(name)` emits the trigger/class header, `entry_method()` emits the execute/invocable signature, and `is_trigger()` is a simple bool (no single-purpose enum).

## Phase 2: Core Node Codegen

### 2.1 FlowAssignment → Apex Assignment ✅
Implemented on `FlowAssignment` and `FlowAssignmentItem`. Supports all operators (Assign, Add, AddAtStart, RemoveFirst, RemoveAll, etc.) with scalar/collection dispatch.

### 2.2 FlowDecision → if/else-if/else ✅
Implemented in `apex_class.rs::handle_decision()` using `FlowRule::to_apex()` and `FlowCondition::to_apex()`. `FlowComparisonOperator` maps to Apex operators (Contains→`.contains()`, IsNull→`== null`, etc.).

### 2.3 FlowLoop → for loop ✅
Implemented in `apex_class.rs::generate_loop()`. Emits `for (SObject item : collection)` using `next_value_connector` for body and `no_more_values_connector` for continuation.

### 2.4 FlowRecordLookup → SOQL query ✅
Implemented on `FlowRecordLookup`. Generates SOQL with dynamic WHERE clauses (filterLogic token replacement), sort, limit, `getFirstRecordOnly` → `LIMIT 1`, and `outputAssignments`.

### 2.5 FlowRecordCreate → insert DML ❌
Stubbed (`todo!()`) in `flow_record_create.rs`.
```apex
SObject__c newRecord = new SObject__c();
newRecord.Field__c = value;
// ... input_assignments
insert newRecord;
assignRecordIdToReference = newRecord.Id;
```

### 2.6 FlowRecordUpdate → update DML ❌
Stubbed (`todo!()`) in `flow_record_update.rs`.
```apex
// With input_reference (in-memory update)
inputReference.Field__c = value;
update inputReference;

// With filters (query + update)
List<SObject__c> records = [SELECT Id FROM SObject__c WHERE Field = :value];
for (SObject__c record : records) {
    record.Field__c = value;
}
update records;
```

### 2.7 FlowRecordDelete → delete DML ❌
Stubbed (`todo!()`) in `flow_record_delete.rs`.
```apex
// With input_reference
delete inputReference;

// With filters
List<SObject__c> records = [SELECT Id FROM SObject__c WHERE Field = :value];
delete records;
```

## Phase 3: Advanced Node Codegen

### 3.1 FlowActionCall → Apex method invocation ❌
Stubbed (`todo!()`) in `flow_action_call.rs`.
```apex
// Invocable method call
ClassName.methodName(inputParam1, inputParam2);
// Or with output
ResultType result = ClassName.methodName(inputParam1);
outputVariable = result.fieldName;
```

### 3.2 FlowFormula → Apex expression ❌
Stubbed (`todo!()`) in `flow_formula.rs`.
```apex
// Formula as a computed variable
DataType formulaName = expression; // Translated from Flow formula syntax to Apex
```

Note: Flow formula syntax differs from Apex. Need a formula-to-Apex translator for expressions like `ISPICKVAL(Field, 'Value')`, `BLANKVALUE(Field, 'default')`, etc.

### 3.3 FlowCollectionProcessor → Collection operations 🟡
Partially implemented in `flow_collection_processor.rs`. The `FlowCollectionProcessorType` enum dispatches to type-specific handlers, but the Filter and Sort handlers are referenced (`to_apex_filter()` / `to_apex_sort()`) yet not actually implemented.
```apex
// Filter — ❌ Referenced but not implemented
// to_apex_filter() method does not exist

// Sort — ❌ Referenced but not implemented
// to_apex_sort() method does not exist

// RecommendationMap — ❌ Stubbed
// TODO: RecommendationMapCollectionProcessor
```

### 3.4 FlowCustomError → Apex exception ✅
Implemented on `FlowCustomError` and `FlowCustomErrorMessage`. Aggregates message strings and emits an Apex exception throw.

### 3.5 FlowApexPluginCall → Apex class invocation ❌
Stubbed (`todo!()`) in `flow_apex_plugin_call.rs`.
Similar to ActionCall but for Apex plugin classes.

### 3.6 FlowSubflow → Subflow invocation ❌
Stubbed (`todo!()`) in `flow_subflow.rs`.
```apex
// Call another flow's generated Apex class
SubflowClassName.execute(inputParams);
```

## Phase 4: Graph Traversal → Code Generation

**Status**: ✅ Implemented in `src/schema/codegen/apex_class.rs`. Recursive block-based traversal converts the flow graph into linear Apex code. `handle_decision()` generates `if/else-if/else`, `generate_loop()` generates `for` loops, and `traverse_until()` stops before convergence points to avoid duplicate emission. Nested decisions are handled recursively.

### Fault Handling

Not yet implemented. `fault_connector` on ActionCall, RecordCreate, RecordUpdate, RecordDelete, RecordLookup should generate `try/catch` blocks routing `$Flow.FaultMessage` to `e.getMessage()`.

## Phase 5: Polish & Testing

### 5.1 Error Handling
- Replace `todo!()` panics with proper error types
- Create `CodegenError` enum with meaningful variants
- Handle missing fields, invalid references, unsupported node types
- `try_to_apex()` in `apex_class.rs` currently catches panics and emits `// TODO: nodeName`

### 5.2 CLI
```bash
metamorflow --input flow.xml --output FlowName
metamorflow -input flow.xml -output FlowName
metamorflow --i flow.xml --o FlowName
metamorflow -i flow.xml -o FlowName
```

## Implementation Priority

| Priority | Item | Rationale | Status |
|----------|------|-----------|--------|
| P0 | CodegenContext + Apex class shell | Foundation for everything | ✅ Done |
| P0 | FlowStart → trigger/entry point | Required for any output | ✅ Done |
| P0 | Graph traversal → linear code | Connects everything together | ✅ Done |
| P0 | FlowAssignment | Most common node type | ✅ Done |
| P0 | FlowDecision + FlowCondition | Branching is core logic | ✅ Done |
| P0 | FlowRecordLookup | Most common DML operation | ✅ Done |
| P0 | FlowLoop | Important for collection processing | ✅ Done |
| P1 | FlowRecordCreate/Update/Delete | Complete CRUD operations | ❌ Stubbed |
| P1 | FlowCustomError | Error handling in flows | ✅ Done |
| P1 | Fault handling (try/catch) | Robustness | ❌ Not started |
| P2 | FlowActionCall | Invocable method support | ❌ Stubbed |
| P2 | FlowFormula | Expression translation needed | ❌ Stubbed |
| P2 | FlowCollectionProcessor | Advanced collection ops | 🟡 Partial |
| P3 | FlowApexPluginCall | Less common | ❌ Stubbed |
| P3 | FlowSubflow | Cross-flow invocation | ❌ Stubbed |
| P3 | CLI | User-facing tool | ❌ Not started |
| P4 | FlowTransform / FlowStep / FlowWait / FlowRecordRollback / FlowOrchestratedStage | Rare/edge-case nodes | ❌ Stubbed |

## Key Risks & Mitigations

| Risk | Mitigation |
|------|-----------|
| Formula syntax differs significantly from Apex | Start with simple formulas, add translation layer incrementally |
| Graph merge points create duplicate code | Convergence detection + `traverse_until()` already implemented |
| ActionCall action types are diverse | Focus on Apex invocable methods first, expand later |
| Screen flows not supported | `is_convertable()` already guards this; clear error message needed |
| Edition 2024 nightly requirement | Document toolchain setup; consider CI with specific nightly version |
