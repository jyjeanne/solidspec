---
type: Rust Function
title: write_test_file
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/evidence.rs#L223-L228
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f665ba3e13e0d07e72cb0a83168b410603036b938b01f4d9f3e962a845e483c9
x-okf-rs-body-hash: sha256:465e8b83dfc9883810bf07795dade398859ee25c16b3679e5fae4bf29d47e6f8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/evidence/baseline_all_not_implemented
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/satisfied_criterion_detected
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/satisfaction_rate_100_gives_satisfied_status
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/low_satisfaction_gives_drifted_status
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_test_file(dir: &Path, name: &str, status: &str, body: &str)`

# Called by

- [baseline_all_not_implemented](../../../../functions/src/core/evidence/baseline_all_not_implemented.md)
- [satisfied_criterion_detected](../../../../functions/src/core/evidence/satisfied_criterion_detected.md)
- [satisfaction_rate_100_gives_satisfied_status](../../../../functions/src/core/evidence/satisfaction_rate_100_gives_satisfied_status.md)
- [low_satisfaction_gives_drifted_status](../../../../functions/src/core/evidence/low_satisfaction_gives_drifted_status.md)
