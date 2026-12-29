---
type: Rust Function
title: translate_placeholder
generated:
  by: okf-rs/0.9.0
  at: "2026-09-03T20:02:30Z"
x-okf-rs-source: src/agents/formats.rs#L4-L21
x-okf-rs-fingerprint: sha256:fe55390e71f3cde9c905870ad44a65e7780ece39cb1b056c33f078de653f1030
x-okf-rs-body-hash: sha256:7e1e1bf5846e358d49075e95182db851bc9121fbb2c520db959308428abc334a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/formats/translate_to_toml_replaces_arguments
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/translate_to_markdown_replaces_args
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/formats/no_double_replacement
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/agents/registry/write_commands_for_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn translate_placeholder(content: &str, target_placeholder: &str) -> String`

# Called by

- [translate_to_toml_replaces_arguments](../../../../functions/src/agents/formats/translate_to_toml_replaces_arguments.md)
- [translate_to_markdown_replaces_args](../../../../functions/src/agents/formats/translate_to_markdown_replaces_args.md)
- [no_double_replacement](../../../../functions/src/agents/formats/no_double_replacement.md)
- [write_commands_for_agent](../../../../functions/src/agents/registry/write_commands_for_agent.md)
