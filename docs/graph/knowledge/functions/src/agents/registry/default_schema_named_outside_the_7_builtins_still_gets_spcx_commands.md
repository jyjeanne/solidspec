---
type: Rust Function
title: default_schema_named_outside_the_7_builtins_still_gets_spcx_commands
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1235-L1257
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2dfda2f9e5578222bf2bd2e3df5b97a509e0113f91dae9d3d0c177dd8f77b025
x-okf-rs-body-hash: sha256:555d3d4d432e0e4010943947b94ef8dd6e63c0dd27ab149cef201ac63c1e93d6
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_custom_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn default_schema_named_outside_the_7_builtins_still_gets_spcx_commands()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [write_custom_schema](../../../../functions/src/agents/registry/write_custom_schema.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
