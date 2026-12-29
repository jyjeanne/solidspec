---
type: Rust Function
title: render_toml
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L29-L31
x-okf-rs-fingerprint: sha256:e307aca2c288cee3e528486b3eafb7b53789993fd6124eb995fc60778fa7aab3
x-okf-rs-body-hash: sha256:8c390a5e75fd6d22f8322e15a3c0ed4a9bdb6d1d4204b6ee9d2be41f78fe9092
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/render_command
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/toml_has_description_and_prompt
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_toml(description: &str, body: &str) -> String`

# Called by

- [render_command](../../../../functions/src/agents/formats/render_command.md)
- [toml_has_description_and_prompt](../../../../functions/src/agents/formats/toml_has_description_and_prompt.md)
