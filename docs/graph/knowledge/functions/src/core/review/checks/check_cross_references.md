---
type: Rust Function
title: check_cross_references
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L255-L288
x-okf-rs-fingerprint: sha256:6889dc0d82e060ca8b125df7fb96be08f87d0654c5350cccd8fdf377645a2f39
x-okf-rs-body-hash: sha256:5548847beba8fc7480f8b5c6a790abdd05da3e93e1284b0d9c6d4c3db6077e76
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/cross_reference_gaps_found
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_cross_references( spec: &spec_parser::ParsedSpec, plan_content: &str, file_name: &str, ) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [cross_reference_gaps_found](../../../../../functions/src/core/review/checks/cross_reference_gaps_found.md)
