---
type: Rust Function
title: write_command_file
generated:
  by: okf-rs/0.9.0
  at: "2026-09-04T15:02:43Z"
x-okf-rs-source: src/agents/registry.rs#L331-L390
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f0ea2e94711318df3321a8b1259f3d37586fe4aa0e7a1ffe6356ee584cb9917d
x-okf-rs-body-hash: sha256:b483efd99f24ecd2df2f5310949afe84dc5182a13f22fff7980ec596ce6cebc6
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/formats/kimi_command_name
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/standard_command_name
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_command_file( project_root: &Path, agent: &AgentConfig, cmd_name: &str, content: &str, ) -> Result<()>`

# Calls

- [kimi_command_name](../../../../functions/src/agents/formats/kimi_command_name.md)
- [standard_command_name](../../../../functions/src/agents/formats/standard_command_name.md)

# Called by

- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
