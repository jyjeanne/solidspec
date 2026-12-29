---
type: Rust Function
title: unregister_removes_apex_skill_directory
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1077-L1091
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a1b71c20ff862ba771ee018f471e4ba493c02867ecaec824eb3899a7b51d07f9
x-okf-rs-body-hash: sha256:4a5baf87912bc271218a6af2e70945b3444306ae96c909c4001f271439d389a2
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_apex_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn unregister_removes_apex_skill_directory()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [register_apex_skill](../../../../functions/src/agents/registry/register_apex_skill.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
