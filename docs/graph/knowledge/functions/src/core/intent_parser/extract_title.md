---
type: Rust Function
title: extract_title
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/intent_parser.rs#L116-L121
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5bab563a87b04906b570d9695dae692ce658ef5af68935890ef5fd79103f8e13
x-okf-rs-body-hash: sha256:43085874fc6ce23ddbe174cac0381bcd669c0d3b4e7c0ac6c4fd097e3ad767d2
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/intent_parser/parse_intent_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_title(content: &str) -> String`

# Called by

- [parse_intent_content](../../../../functions/src/core/intent_parser/parse_intent_content.md)
