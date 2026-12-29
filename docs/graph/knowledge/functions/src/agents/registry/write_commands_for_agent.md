---
type: Rust Function
title: write_commands_for_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L280-L328
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:36cec6d4f2edce86e95b2b04b7ecec9c0c0d5f2e2bf055d84dfa408548bd6dd4
x-okf-rs-body-hash: sha256:f096210ebd37ec6935e07d24485e253b1df48507c6cf4e90ffc18b613d21a642
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/formats/translate_placeholder
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/guardrails/compliance_footer
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/adjust_script_paths
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/render_copilot_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/render_copilot_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/render_opencode_skill
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/render_command
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_command_file
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/register_commands
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/register_all_schema_spcx_commands
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_commands_for_agent( project_root: &Path, agent: &AgentConfig, commands: &[(String, &str, String)], ) -> Result<()>`

# Calls

- [translate_placeholder](../../../../functions/src/agents/formats/translate_placeholder.md)
- [compliance_footer](../../../../functions/src/agents/guardrails/compliance_footer.md)
- [adjust_script_paths](../../../../functions/src/agents/formats/adjust_script_paths.md)
- [render_copilot_agent](../../../../functions/src/agents/formats/render_copilot_agent.md)
- [render_copilot_prompt](../../../../functions/src/agents/formats/render_copilot_prompt.md)
- [render_opencode_skill](../../../../functions/src/agents/formats/render_opencode_skill.md)
- [render_command](../../../../functions/src/agents/formats/render_command.md)
- [write_command_file](../../../../functions/src/agents/registry/write_command_file.md)

# Called by

- [register_commands](../../../../functions/src/agents/registry/register_commands.md)
- [register_all](../../../../functions/src/agents/registry/register_all.md)
- [register_all_schema_spcx_commands](../../../../functions/src/agents/registry/register_all_schema_spcx_commands.md)
