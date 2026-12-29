---
type: Rust Function
title: no_override_falls_back_to_embedded_default
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L798-L807
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1c588dbf3df85413b3370d26914a89c0cabf55bd7022dc105c2c09d497fbe9b8
x-okf-rs-body-hash: sha256:36b50861e24114fb69d18b471c0cbb8edc16c6a581d15a3972c656f6f885f928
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

`fn no_override_falls_back_to_embedded_default()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
