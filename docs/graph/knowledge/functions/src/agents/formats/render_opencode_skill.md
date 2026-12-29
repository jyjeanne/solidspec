---
type: Rust Function
title: render_opencode_skill
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L73-L82
x-okf-rs-fingerprint: sha256:9af6cd4c1a2a52030536ab328208970e2b4427d62aca6bc4e414b8c48528c214
x-okf-rs-body-hash: sha256:8863fc037d1f922c0cc94c9d310a5b47a11118ae103b5d691be2811d8287649b
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/formats/standard_command_name
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/formats/opencode_skill_has_name_and_description
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_opencode_skill(cmd_name: &str, description: &str, body: &str) -> String`

# Calls

- [standard_command_name](../../../../functions/src/agents/formats/standard_command_name.md)

# Called by

- [opencode_skill_has_name_and_description](../../../../functions/src/agents/formats/opencode_skill_has_name_and_description.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
