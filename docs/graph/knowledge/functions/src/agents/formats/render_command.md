---
type: Rust Function
title: render_command
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L34-L39
x-okf-rs-fingerprint: sha256:097fa6e0d6e733f940ff3fbc4a8f0d766c1d7b7454fc6aa514fdfd34dda15043
x-okf-rs-body-hash: sha256:bdb6e0294cf7fc7192353fe5d76f1064ca360d47a140bd37181db86a8e504d17
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/formats/render_markdown
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/render_toml
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_command(format: AgentFormat, description: &str, body: &str) -> String`

# Calls

- [render_markdown](../../../../functions/src/agents/formats/render_markdown.md)
- [render_toml](../../../../functions/src/agents/formats/render_toml.md)

# Called by

- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
