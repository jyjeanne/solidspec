---
type: Rust Function
title: unregister_removes_kimi_dirs
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L876-L884
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d7615be274b5496a22a8172dbe7e754fe9a2ec12f5d605a543630ef49c98a4dc
x-okf-rs-body-hash: sha256:4e05b336114690a5510cdf685d42267205414b0f5b6ba7557b62f561f00aa336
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

`fn unregister_removes_kimi_dirs()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
