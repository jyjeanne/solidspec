---
type: Rust Function
title: apex_command_file_contains_apex_workflow_text
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L1316-L1330
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:aab339648f78cf136d0c5e7e2147b0541e472931cd3f5df3d7097e098ebd2a1e
x-okf-rs-body-hash: sha256:3a132bccbcda74eef40a0e012dd498d1da153257bf858012cfb1f0ed337f8041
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

`fn apex_command_file_contains_apex_workflow_text()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
