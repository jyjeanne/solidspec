---
type: Rust Function
title: unregister_removes_custom_named_default_schema_spcx_commands_too
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1292-L1313
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:52c66807fd4f12275f563af592ffecbc29e768d397df38bfa11b85dd62fa7d14
x-okf-rs-body-hash: sha256:b462d1b8cbfec9dfcd42e226835b56fa75612c095e4748e54c76c2fe4793cc25
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_custom_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn unregister_removes_custom_named_default_schema_spcx_commands_too()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [write_custom_schema](../../../../functions/src/agents/registry/write_custom_schema.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
