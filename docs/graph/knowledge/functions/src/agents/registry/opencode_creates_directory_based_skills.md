---
type: Rust Function
title: opencode_creates_directory_based_skills
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L920-L948
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:bb99d8ac9b93ca23566fcc4dd2c387579fdaa9d3519ed19700548f4065c6139d
x-okf-rs-body-hash: sha256:133bd2995f52c4a4b32917b3346b8dec6342d9e5782e40a50f4a5adf95e16e30
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/config/find_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn opencode_creates_directory_based_skills()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
