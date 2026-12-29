---
type: Rust Function
title: unregister_removes_per_schema_spcx_commands
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1209-L1232
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:00d667f70b606f5984a7815121d75f47097ce704e136ed24deea282aced111a4
x-okf-rs-body-hash: sha256:5c80f2806642c9545b5ab4a8a88cb573407b52f5cf7dea20770f52489927db4e
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn unregister_removes_per_schema_spcx_commands()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
- [names](../../../../functions/src/core/schema/names.md)
- [schema_short_name](../../../../functions/src/agents/spcx/schema_short_name.md)
