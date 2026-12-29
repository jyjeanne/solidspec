---
type: Rust Function
title: auth_without_mitigation_raises_high_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L317-L332
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:2867bbdd43b53f4b7d34e789461132cf12c655604f0d9f33c67c131033088011
x-okf-rs-body-hash: sha256:da41dde336efdb03ffd72583867683f89a81bc0c5d924307e89ec32d27d494e6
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

`fn auth_without_mitigation_raises_high_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
