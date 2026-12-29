---
type: Rust Function
title: check_requirement_quality
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L177-L217
x-okf-rs-fingerprint: sha256:d0df12c7c4f78d61ecef3165669d2258c43ae586ac283d92ca3148c14428b321
x-okf-rs-body-hash: sha256:93e013cb2f11d2a60b2a8258538092048b6de6b4ac9d81f18f0e942acfdaf21b
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/review/checks/empty_spec_means_no_requirements
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_requirement_quality(spec: &spec_parser::ParsedSpec) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
- [empty_spec_means_no_requirements](../../../../../functions/src/core/review/checks/empty_spec_means_no_requirements.md)
