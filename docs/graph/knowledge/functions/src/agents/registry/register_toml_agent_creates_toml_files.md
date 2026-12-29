---
type: Rust Function
title: register_toml_agent_creates_toml_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L810-L823
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8305db97e64f76360712beea6f11425d97b068bf30f25373a4a60b1559b23222
x-okf-rs-body-hash: sha256:44fa3ce71cd7213fdb77e604603f11653a79ba67d8dc3802a71198b4ce25538c
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn register_toml_agent_creates_toml_files()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
