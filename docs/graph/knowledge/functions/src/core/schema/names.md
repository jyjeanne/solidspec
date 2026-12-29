---
type: Rust Function
title: names
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L57-L67
x-okf-rs-fingerprint: sha256:8e38d35858f16a12800a5e58a27816edbaffe9330e95b7e7ffd6d09e54c5779e
x-okf-rs-body-hash: sha256:a54377bce0d7795bd134ddcf2de958a64b4d67b81eb4fda8953afde0daeb7814
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands_covers_every_builtin_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_removes_per_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/every_builtin_schema_generates_without_error
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/every_builtin_schema_runs_its_phases_in_narrative_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn names() -> Vec<&'static str>`

# Called by

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
- [unregister_all_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_all_schema_spcx_commands.md)
- [register_all_schema_spcx_commands_covers_every_builtin_schema](../../../../functions/src/agents/registry/register_all_schema_spcx_commands_covers_every_builtin_schema.md)
- [unregister_removes_per_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_removes_per_schema_spcx_commands.md)
- [every_builtin_schema_generates_without_error](../../../../functions/src/agents/spcx/every_builtin_schema_generates_without_error.md)
- [every_builtin_schema_runs_its_phases_in_narrative_order](../../../../functions/src/core/pipeline/every_builtin_schema_runs_its_phases_in_narrative_order.md)
- [list_available_schemas](../../../../functions/src/core/schema/list_available_schemas.md)
