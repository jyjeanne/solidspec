---
type: Rust Function
title: render_markdown
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L24-L26
x-okf-rs-fingerprint: sha256:fe38e52f7c78276fd86da50ad32a181ff1887193c94f63630e8a2083a02bb4d8
x-okf-rs-body-hash: sha256:c2336c1f4e3a2ce5255e3dc4421ca336458b27ee6da21360470bf1e27d43a051
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/render_command
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/markdown_has_frontmatter_delimiters
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn render_markdown(description: &str, body: &str) -> String`

# Called by

- [render_command](../../../../functions/src/agents/formats/render_command.md)
- [markdown_has_frontmatter_delimiters](../../../../functions/src/agents/formats/markdown_has_frontmatter_delimiters.md)
