---
type: Rust Function
title: command_body
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L39-L65
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8923dc7350bb217fd37916f005d25401dd50c7b5cc1fa4eea6d6bb8f091f364d
x-okf-rs-body-hash: sha256:ad3f08d5555e8db3fab6f2e351b3780adf00c3b7fd713e8d4a95de2bb54676d4
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/command_body_generic_fallback_for_unknown_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn command_body(cmd_name: &str, project_root: &Path) -> String`

# Called by

- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [command_body_generic_fallback_for_unknown_phase](../../../../functions/src/agents/registry/command_body_generic_fallback_for_unknown_phase.md)
