---
type: Rust Function
title: sql_with_documented_parameterization_has_no_injection_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L389-L408
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:df6cda3895d22f99467b6c4e3d00a38037ce00558e3945f576b130bb9c078894
x-okf-rs-body-hash: sha256:66fe62edcd69ab9312afd7b430b029380ece58c4d21dcf5d7f5d55745f50d5ed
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

`fn sql_with_documented_parameterization_has_no_injection_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
