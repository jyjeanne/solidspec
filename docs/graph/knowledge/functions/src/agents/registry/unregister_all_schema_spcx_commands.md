---
type: Rust Function
title: unregister_all_schema_spcx_commands
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L518-L593
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:87feabb283f4f91ffdab3415b4148f46bd9ea27bd02b30a6ccea4eb050115624
x-okf-rs-body-hash: sha256:0082b24a970a5f7280f86052d9b05d152c9cedc9e31a520e95a8ecb13495fdcc
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/names
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/spcx/schema_short_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/kimi_command_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/standard_command_name
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/unregister_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn unregister_all_schema_spcx_commands( project_root: &Path, agent: &AgentConfig, default_schema_name: Option<&str>, ) -> Result<()>`

# Calls

- [names](../../../../functions/src/core/schema/names.md)
- [schema_short_name](../../../../functions/src/agents/spcx/schema_short_name.md)
- [kimi_command_name](../../../../functions/src/agents/formats/kimi_command_name.md)
- [standard_command_name](../../../../functions/src/agents/formats/standard_command_name.md)

# Called by

- [unregister_commands](../../../../functions/src/agents/registry/unregister_commands.md)
