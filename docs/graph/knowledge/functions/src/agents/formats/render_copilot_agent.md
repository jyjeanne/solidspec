---
type: Rust Function
title: render_copilot_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L48-L57
x-okf-rs-fingerprint: sha256:8e5aeb4bc43cf6b224374cd5c3d9b6196b8c7d8501ce6bb3acaaab234f38ba47
x-okf-rs-body-hash: sha256:180450c5801618cb2df8521f51542c29209d8cd7fea8ad879a5593cf231e08e8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_copilot_agent(description: &str, body: &str) -> String`

# Called by

- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
