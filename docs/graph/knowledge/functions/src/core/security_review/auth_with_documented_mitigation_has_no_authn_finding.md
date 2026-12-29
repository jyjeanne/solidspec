---
type: Rust Function
title: auth_with_documented_mitigation_has_no_authn_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L335-L350
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d542731b477cd675fdc395b4a161b980385d8069f354c7f03a453bfe74a9895b
x-okf-rs-body-hash: sha256:397945367c20b4b593784a0fa2ae1f837e4d5d871e96462ed3b87f1dc046a5bf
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

`fn auth_with_documented_mitigation_has_no_authn_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
