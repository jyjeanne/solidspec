---
type: Rust Function
title: unregister_removes_claude_spcx_explore_file
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1128-L1135
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a74525059360c18a9d090899cb70e7e22b0526b30136d644b82f123f62218284
x-okf-rs-body-hash: sha256:8cec64e923e1a7437a115cc97f342e9be1779410a9ea09c1641997b0aa634afa
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn unregister_removes_claude_spcx_explore_file()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
