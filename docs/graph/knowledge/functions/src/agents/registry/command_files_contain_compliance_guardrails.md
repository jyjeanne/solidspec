---
type: Rust Function
title: command_files_contain_compliance_guardrails
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L985-L996
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:373674eaeffaed49005dcb8ec24d959f0c0cacc435de3380dd42d5508a5ab237
x-okf-rs-body-hash: sha256:4899d5a0cc4bab0fd2987ab3b832efbe729b1730a038f6613531923211ec1766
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

`fn command_files_contain_compliance_guardrails()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
