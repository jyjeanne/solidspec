---
type: Rust Function
title: tokenized_payment_data_has_no_cryptographic_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L431-L448
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:87b82876ecac422cad06df9ca8ab68243111f03f72eb862e2fa6d50c91f74a1c
x-okf-rs-body-hash: sha256:13cbdc6af1011ceda4378a560dbe52f770386ede739d15745f0945760e006733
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

`fn tokenized_payment_data_has_no_cryptographic_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
