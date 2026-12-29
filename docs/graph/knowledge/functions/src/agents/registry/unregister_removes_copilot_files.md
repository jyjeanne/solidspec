---
type: Rust Function
title: unregister_removes_copilot_files
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L858-L873
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:48d94e34f9e1c7a4a6cf8f3917d83da913f064551795b3b83791e909bd98161e
x-okf-rs-body-hash: sha256:820b6b9f09030b6a57793dd8ddc3ca971e7c8818e75e093a66b847f0aa29533c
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

`fn unregister_removes_copilot_files()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
