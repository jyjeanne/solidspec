---
type: Rust Function
title: render_copilot_prompt
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L60-L69
x-okf-rs-fingerprint: sha256:04fc27e69b942dab0f954b38a76ce9216ad45d02dc2af69c4d68cd56c03014e8
x-okf-rs-body-hash: sha256:19f9942e52e14c241d6c051bed41b18a19623ecc38c30fde4e8dd24e56eb37af
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_copilot_prompt(description: &str, body: &str) -> String`

# Called by

- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
