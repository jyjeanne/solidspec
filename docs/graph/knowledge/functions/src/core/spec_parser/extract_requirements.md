---
type: Rust Function
title: extract_requirements
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/core/spec_parser.rs#L109-L117
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:430ae583b9832cf7672e10305acc39fc0cfdf0de4aa4ad4bb0bcb105be074218
x-okf-rs-body-hash: sha256:a7be3cb74762120f1258f6c478e7660b02c5ff59072aff8a1da86da04959ca69
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/spec_parser/parse_spec_content
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_requirements(content: &str) -> Vec<Requirement>`

# Called by

- [parse_spec_content](../../../../functions/src/core/spec_parser/parse_spec_content.md)
