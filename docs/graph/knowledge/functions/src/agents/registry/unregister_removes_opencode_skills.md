---
type: Rust Function
title: unregister_removes_opencode_skills
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L951-L959
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:306da4e559c1863ffd099f0bdd8ac0a725c1b70cad7296fd1b94230e780bef42
x-okf-rs-body-hash: sha256:64667e0d569c28679da8837b025e318f7e3dbb2b8c71b305260809a367da92fb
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

`fn unregister_removes_opencode_skills()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
