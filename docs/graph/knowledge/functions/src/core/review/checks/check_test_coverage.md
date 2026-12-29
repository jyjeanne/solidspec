---
type: Rust Function
title: check_test_coverage
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L326-L395
x-okf-rs-fingerprint: sha256:792e1f9c4e0f63417f5a9bcc7b060418e0fbdb99b2c6a39afe4666f21e0786c9
x-okf-rs-body-hash: sha256:3820904cab1993ee1e386984aefecfe4b90eef591ae7dcfcefc768394f53bc89
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_test_coverage( spec: &spec_parser::ParsedSpec, tests_dir: &Path, ) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
