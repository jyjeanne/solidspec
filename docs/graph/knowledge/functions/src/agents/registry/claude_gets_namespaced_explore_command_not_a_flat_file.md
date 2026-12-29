---
type: Rust Function
title: claude_gets_namespaced_explore_command_not_a_flat_file
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1100-L1112
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bb2d555b6e6ce92b6f136d341335b04f4f7799e5f267a2978f8ebea5a840471f
x-okf-rs-body-hash: sha256:1956c15c9a6d7e05647cc23be52c5bd02493bdb7ac61a083277951fcc7b166c7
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

`fn claude_gets_namespaced_explore_command_not_a_flat_file()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
