---
type: Rust Function
title: kimi_command_name
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L85-L87
x-okf-rs-fingerprint: sha256:86488a41af1370f361c9959d61bf632969d7e44babc10726e49f48d898564a48
x-okf-rs-body-hash: sha256:4db4fc3004399ed92f03559954c0fc3e1d413f3920aeed13b495742b9ebe4d5e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/kimi_dot_separator_naming
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_command_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/unregister_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn kimi_command_name(cmd: &str) -> String`

# Called by

- [kimi_dot_separator_naming](../../../../functions/src/agents/formats/kimi_dot_separator_naming.md)
- [write_command_file](../../../../functions/src/agents/registry/write_command_file.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
- [unregister_all_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_all_schema_spcx_commands.md)
