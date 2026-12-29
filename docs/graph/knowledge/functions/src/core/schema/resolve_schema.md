---
type: Rust Function
title: resolve_schema
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L117-L145
x-okf-rs-fingerprint: sha256:cbd7f62425f5099bb439617fe95f919b602a705a07b41bc9b11c0026a4a9b2b6
x-okf-rs-body-hash: sha256:249697610a97062241701cee6fc7fb289a676fc22fe03f24391a741a8741ed93
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/by_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/init/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/load_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_builtin_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_unknown_is_an_error_listing_the_available_schemas
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_project_local_override
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_apex_driven_builtin
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_intent_apex_builtin
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn resolve_schema(name: &str, project_root: &Path) -> Result<(WorkflowSchema, SchemaSource)>`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [by_name](../../../../functions/src/core/schema/by_name.md)
- [list_available_schemas](../../../../functions/src/core/schema/list_available_schemas.md)

# Called by

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
- [run](../../../../functions/src/cli/init/run.md)
- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [load_graph](../../../../functions/src/core/schema/load_graph.md)
- [resolve_builtin_schema](../../../../functions/src/core/schema/resolve_builtin_schema.md)
- [resolve_unknown_is_an_error_listing_the_available_schemas](../../../../functions/src/core/schema/resolve_unknown_is_an_error_listing_the_available_schemas.md)
- [resolve_project_local_override](../../../../functions/src/core/schema/resolve_project_local_override.md)
- [resolve_apex_driven_builtin](../../../../functions/src/core/schema/resolve_apex_driven_builtin.md)
- [resolve_intent_apex_builtin](../../../../functions/src/core/schema/resolve_intent_apex_builtin.md)
