---
type: Rust Function
title: list_available_schemas
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L163-L220
x-okf-rs-fingerprint: sha256:18871073dc5cde5bd5e6446ec2f0e6884497210d22c271b6ac2cdffa95a96f9c
x-okf-rs-body-hash: sha256:7e6b1ad8a2dff443c1279b220f08384e4a1b5cd6209ae16159e720304b0c93c0
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/by_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/cli/schemas/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas_includes_builtins
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas_project_local_uses_directory_name_not_yaml_label
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas_includes_apex_schemas
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn list_available_schemas(project_root: &Path) -> Vec<SchemaInfo>`

# Calls

- [names](../../../../functions/src/core/schema/names.md)
- [by_name](../../../../functions/src/core/schema/by_name.md)
- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)

# Called by

- [run](../../../../functions/src/cli/schemas/run.md)
- [resolve_schema](../../../../functions/src/core/schema/resolve_schema.md)
- [list_available_schemas_includes_builtins](../../../../functions/src/core/schema/list_available_schemas_includes_builtins.md)
- [list_available_schemas_project_local_uses_directory_name_not_yaml_label](../../../../functions/src/core/schema/list_available_schemas_project_local_uses_directory_name_not_yaml_label.md)
- [list_available_schemas_includes_apex_schemas](../../../../functions/src/core/schema/list_available_schemas_includes_apex_schemas.md)
