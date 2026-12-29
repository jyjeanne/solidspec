---
type: Rust Function
title: schema_short_name
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/agents/spcx.rs#L82-L94
x-okf-rs-fingerprint: sha256:6262632e237d357ef05c98a70f1021c3b229807c2f0451ca2feaf72204ce4899
x-okf-rs-body-hash: sha256:654cf895b30d90735c29b8dcb391b07ed0a9a07a9797cc4a222a81fb178a8bf8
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
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name_maps_every_builtin_and_is_hyphen_free
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name_passes_through_unknown_names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/schemas/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn schema_short_name(schema_name: &str) -> String`

# Called by

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
- [unregister_all_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_all_schema_spcx_commands.md)
- [register_all_schema_spcx_commands_covers_every_builtin_schema](../../../../functions/src/agents/registry/register_all_schema_spcx_commands_covers_every_builtin_schema.md)
- [unregister_removes_per_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_removes_per_schema_spcx_commands.md)
- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
- [schema_short_name_maps_every_builtin_and_is_hyphen_free](../../../../functions/src/agents/spcx/schema_short_name_maps_every_builtin_and_is_hyphen_free.md)
- [schema_short_name_passes_through_unknown_names](../../../../functions/src/agents/spcx/schema_short_name_passes_through_unknown_names.md)
- [run](../../../../functions/src/cli/schemas/run.md)
