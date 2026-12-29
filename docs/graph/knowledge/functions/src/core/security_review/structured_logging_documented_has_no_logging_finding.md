---
type: Rust Function
title: structured_logging_documented_has_no_logging_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L451-L468
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:13473837ee596ff509182d8fb28943ce33cc405753c884b1e483eea1215704c1
x-okf-rs-body-hash: sha256:b2e3913d635e959e5e464963e8a7a4a219302fab10e0308822d6b9266be3afc5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/security_review/write_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/security_review/run_security_review
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn structured_logging_documented_has_no_logging_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
