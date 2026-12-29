---
type: Rust Function
title: register_all_schema_spcx_commands_covers_every_builtin_schema
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1143-L1157
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:70adc97d652bf6fb6add84eba4d5fb078baad15ed2c2d2e45434aa82a884c640
x-okf-rs-body-hash: sha256:f57d82eb78fe3b4353a9af8c7a4534480aa94fc0cd460c53915a6acb338d2739
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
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

`fn register_all_schema_spcx_commands_covers_every_builtin_schema()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
- [names](../../../../functions/src/core/schema/names.md)
- [schema_short_name](../../../../functions/src/agents/spcx/schema_short_name.md)
