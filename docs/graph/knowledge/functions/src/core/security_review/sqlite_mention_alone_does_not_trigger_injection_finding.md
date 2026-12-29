---
type: Rust Function
title: sqlite_mention_alone_does_not_trigger_injection_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L411-L428
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b185efe2241d82563ceee463d985c5b3206c061ef6474a26b46736d45d20cb3d
x-okf-rs-body-hash: sha256:8ab2e27e3e39b3f1d0e41c6e1e80243f7f16569212910153f8a7c6d9f638183a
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

`fn sqlite_mention_alone_does_not_trigger_injection_finding()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
