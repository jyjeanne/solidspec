---
type: Rust Function
title: standard_command_name
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L90-L92
x-okf-rs-fingerprint: sha256:889690738df35bac47c97e6561503cb6a9d664d7fffe3319c5f9caff26a4e1ba
x-okf-rs-body-hash: sha256:dcc3c419fe7a61b7e57247de21fde4a7a75a3ff6734f86f030bb9574d406ff27
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/render_opencode_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/standard_hyphen_separator_naming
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

`pub fn standard_command_name(cmd: &str) -> String`

# Called by

- [render_opencode_skill](../../../../functions/src/agents/formats/render_opencode_skill.md)
- [standard_hyphen_separator_naming](../../../../functions/src/agents/formats/standard_hyphen_separator_naming.md)
- [write_command_file](../../../../functions/src/agents/registry/write_command_file.md)
- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
- [unregister_all_schema_spcx_commands](../../../../functions/src/agents/registry/unregister_all_schema_spcx_commands.md)
