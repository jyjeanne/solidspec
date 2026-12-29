---
type: Rust Function
title: project_local_override_wins_over_embedded_command_body
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L780-L795
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3e4cc1c21903755c748c2419dde17e50393c480d0d93ba9ac458d0bc934b10a3
x-okf-rs-body-hash: sha256:191c643c70745929367ca815de4e6b04111ece563b6455cd8bb49adae5ac767e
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

`fn project_local_override_wins_over_embedded_command_body()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
