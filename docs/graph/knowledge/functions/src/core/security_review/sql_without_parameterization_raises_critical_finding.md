---
type: Rust Function
title: sql_without_parameterization_raises_critical_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L353-L368
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:70dafa6051cf04ecf3bc6de79057bf0cf58f317e70c0afc5b2424abc328bb52f
x-okf-rs-body-hash: sha256:3e0906d4736cfa7f849d199223e9be31e4d77943225d1c4c3e3d4fb72f67627c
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

`fn sql_without_parameterization_raises_critical_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
