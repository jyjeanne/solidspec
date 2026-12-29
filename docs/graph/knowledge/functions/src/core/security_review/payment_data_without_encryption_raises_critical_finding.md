---
type: Rust Function
title: payment_data_without_encryption_raises_critical_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L371-L386
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9556fd86a3f5cb6a24f809a1db89eba392a90f918cba4642f3939f8e6ac73a98
x-okf-rs-body-hash: sha256:9b2180dec808ca485b441350f64138b2ae0e7ac894abf2e6586903e6df0d3524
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

`fn payment_data_without_encryption_raises_critical_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
