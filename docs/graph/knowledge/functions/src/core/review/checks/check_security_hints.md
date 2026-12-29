---
type: Rust Function
title: check_security_hints
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:20:59Z"
x-okf-rs-source: src/core/review/checks.rs#L398-L424
x-okf-rs-fingerprint: sha256:10a9a50d94bfdfd7eebaacf16cc8326ea2ee26d188c038536bb653704480e6fc
x-okf-rs-body-hash: sha256:a62048a0b246ee1e4db627b6abd35338ae359030a093808d8efda73a195e6252
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn check_security_hints(plan_content: &str, spec_content: &str) -> Vec<ReviewFinding>`

# Called by

- [preflight_review](../../../../../functions/src/core/review/preflight_review.md)
