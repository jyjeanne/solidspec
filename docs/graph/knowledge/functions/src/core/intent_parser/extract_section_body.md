---
type: Rust Function
title: extract_section_body
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L142-L162
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:735057643acc779d2d7b67cb824218f454cc71c3360fa4914e6d2398898a77f6
x-okf-rs-body-hash: sha256:9172ea2c8a466793729534289f7f7af6abf499e7fb34babbdb1e1447a8370d97
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_section_body(content: &str, section: &str) -> String`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)
