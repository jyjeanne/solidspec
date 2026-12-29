---
type: Rust Function
title: default_schema_short_name_colliding_with_a_builtin_errors_instead_of_overwriting
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1260-L1275
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:330566cc5287187389ec12f5f08bd482e6bfb04628b50c430d8455e08a265e79
x-okf-rs-body-hash: sha256:a99a581369b072d86d196c19a3419a4149393b0a6b8db28f7f3350103f47053b
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/registry/write_custom_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn default_schema_short_name_colliding_with_a_builtin_errors_instead_of_overwriting()`

# Calls

- [write_custom_schema](../../../../functions/src/agents/registry/write_custom_schema.md)
- [all_schema_spcx_commands](../../../../functions/src/agents/registry/all_schema_spcx_commands.md)
