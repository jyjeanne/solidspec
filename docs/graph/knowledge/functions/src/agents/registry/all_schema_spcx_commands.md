---
type: Rust Function
title: all_schema_spcx_commands
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L205-L249
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9900d9201186cc26d18b0bf9ccc18dabbee195427986bf371ae4e2dd5c964521
x-okf-rs-body-hash: sha256:7d485be5afe2b8480620088acab77ab99a1ca849f9a022b0672f077a60e1603d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/push_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/default_schema_short_name_colliding_with_a_builtin_errors_instead_of_overwriting
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/default_schema_short_name_colliding_with_a_builtin_case_insensitively_also_errors
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn all_schema_spcx_commands( project_root: &Path, default_schema_name: &str, ) -> Result<Vec<(String, &'static str, String)>>`

# Calls

- [names](../../../../functions/src/core/schema/names.md)
- [schema_short_name](../../../../functions/src/agents/spcx/schema_short_name.md)
- [resolve_schema](../../../../functions/src/core/schema/resolve_schema.md)
- [push_spcx_commands](../../../../functions/src/agents/registry/push_spcx_commands.md)

# Called by

- [register_all](../../../../functions/src/agents/registry/register_all.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
- [default_schema_short_name_colliding_with_a_builtin_errors_instead_of_overwriting](../../../../functions/src/agents/registry/default_schema_short_name_colliding_with_a_builtin_errors_instead_of_overwriting.md)
- [default_schema_short_name_colliding_with_a_builtin_case_insensitively_also_errors](../../../../functions/src/agents/registry/default_schema_short_name_colliding_with_a_builtin_case_insensitively_also_errors.md)
