---
type: Rust Function
title: check_section_completeness
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L83-L115
x-okf-rs-fingerprint: sha256:42ca86dc420ad1133b0db03b615e8e47ddbfa3a10119727f785fc9d3c2ae59b2
x-okf-rs-body-hash: sha256:eb43106a9ddc2cefad9ac6ad1f38915019eced7576710b6b9e60e250544c426e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/missing_sections_detected
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_section_completeness(content: &str) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [missing_sections_detected](../../../../../functions/src/core/review/checks/missing_sections_detected.md)
