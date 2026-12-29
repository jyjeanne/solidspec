---
type: Rust Function
title: is_valid_feature_branch
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L102-L104
x-okf-rs-fingerprint: sha256:40f41622724c20024271730e8080b9c6aa77d7cec4a314e029002a6f596223f4
x-okf-rs-body-hash: sha256:eab7c4d4aa3abcffa0210d17a57cdd3af1ab0de589abf93131e97e375163255e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/is_valid_feature_branch_matches_pattern
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_valid_feature_branch(name: &str) -> bool`

# Called by

- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [is_valid_feature_branch_matches_pattern](../../../../functions/src/core/feature/is_valid_feature_branch_matches_pattern.md)
