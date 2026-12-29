---
type: Rust Function
title: extract_inline_field
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L123-L128
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2a8558b90f47d769cd39ff8118f6de8b9710ca3c16b12946891815e8b49a5e26
x-okf-rs-body-hash: sha256:e633f143f2baa48cc8e40f2beeaebed10ea50e2ffdc5dc2164988f934af4e7b8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_inline_field(content: &str, re: &Regex) -> String`

# Called by

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)
