---
type: Rust Function
title: copilot_creates_agent_md_and_prompt_md
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L826-L840
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:fdd964ae3b55d9d25df5b82d2c1208d96512431e2c3f024b6bf8ba2fac91c00b
x-okf-rs-body-hash: sha256:ad6858b3c21a847ce6ded1b7c74dc9dca9e2639fd3482d588a3a1214f47f8316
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

`fn copilot_creates_agent_md_and_prompt_md()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
