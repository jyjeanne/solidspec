---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/cli/schemas.rs#L11-L53
x-okf-rs-fingerprint: sha256:cecf60949c2854c693f77be3cb06f2e8c30be93e14931642684e9bf0f96a4d36
x-okf-rs-body-hash: sha256:d9763e2f32734aac5893b12f67c9168612d9c0aa0a131fe9328ee7a9944dbcde
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/list_available_schemas
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/config/project_default_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run() -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [list_available_schemas](../../../../functions/src/core/schema/list_available_schemas.md)
- [project_default_schema](../../../../functions/src/config/project_default_schema.md)
- [schema_short_name](../../../../functions/src/agents/spcx/schema_short_name.md)
