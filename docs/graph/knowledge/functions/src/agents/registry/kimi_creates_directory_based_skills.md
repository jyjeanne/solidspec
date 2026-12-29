---
type: Rust Function
title: kimi_creates_directory_based_skills
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L843-L855
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8cc79d21ae91f7da0206a8905171623a077665ca77437b8c83d04c70a39897b1
x-okf-rs-body-hash: sha256:e8bec25b19c6edd270852cf69be7531b153cfa0e0a2c683e771d54286506d4e9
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

`fn kimi_creates_directory_based_skills()`

# Calls

- [find_agent](../../../../functions/src/agents/config/find_agent.md)
- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
