---
type: Rust Function
title: check_ambiguous_language
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L118-L174
x-okf-rs-fingerprint: sha256:5a5630ad624c730baebd06cb1a587a22d5ca4adab7640a7b963e71a4d5132255
x-okf-rs-body-hash: sha256:e708de568bf59b60eae06fd9ccfb626c7f7c594c6c9b49edf1a274da8ae573fd
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/ambiguous_language_flagged
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_ambiguous_language(content: &str) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [ambiguous_language_flagged](../../../../../functions/src/core/review/checks/ambiguous_language_flagged.md)
