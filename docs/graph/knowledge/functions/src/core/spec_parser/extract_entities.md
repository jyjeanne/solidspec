---
type: Rust Function
title: extract_entities
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L137-L142
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e5629b17bbc6e7faa10675b1a56a3a7274f9b64d86436d72098bda392c5f3782
x-okf-rs-body-hash: sha256:177ba129b1d607647105fd15e6d1ba3dbec1ca52d2085873e790c434db55f90d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_entities(content: &str) -> Vec<String>`

# Calls

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)
