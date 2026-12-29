---
type: Rust Function
title: clean_plan_with_no_sensitive_topics_has_no_findings
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-07-27T02:34:15Z"
x-okf-rs-source: src/core/security_review.rs#L304-L314
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:44e3861b48904b85aac9b89a26079416d0b8c14d6671c494d4fe61839bbd1497
x-okf-rs-body-hash: sha256:496d9b77ffed6f97927441fd37a69473e903d3aabb36e808b0fe6ab929a06524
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

`fn clean_plan_with_no_sensitive_topics_has_no_findings()`

# Calls

- [write_feature](../../../../functions/src/core/security_review/write_feature.md)
- [run_security_review](../../../../functions/src/core/security_review/run_security_review.md)
