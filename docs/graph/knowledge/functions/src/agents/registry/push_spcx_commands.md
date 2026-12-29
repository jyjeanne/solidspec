---
type: Rust Function
title: push_spcx_commands
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L255-L271
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:08b214a83374237de9d1670354f75387e38d1321172d62b71aa9c22009d9c3a0
x-okf-rs-body-hash: sha256:f4224db552c2fc4e683e8affeea4e50988f070ed7762e79f929d45d571978237
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn push_spcx_commands( commands: &mut Vec<(String, &'static str, String)>, short: &str, schema: &crate::core::schema::WorkflowSchema, ) -> Result<()>`

# Calls

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)

# Called by

- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
