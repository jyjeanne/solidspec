---
type: Rust Function
title: other_agents_get_flat_explore_command
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1115-L1125
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:034220fbf2d0d6ff9ea33742fbe66d8338693196c7da4d88dfec4a26a22e1bf9
x-okf-rs-body-hash: sha256:9551ae759af4f2c372f1274565ea1c3c44e0e5646e11e41819fd919ff10e1366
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

`fn other_agents_get_flat_explore_command()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
