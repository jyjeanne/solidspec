---
type: Rust Function
title: drift_detects_unsatisfied_criteria
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L826-L845
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6378071c3a3aa4a94266652b63e416a398da2e97e3e02f625636eaeca6dc880d
x-okf-rs-body-hash: sha256:eab8ca0e139f902c296c0b7b13baeedcf8ab375f2aebc2308271696108ff6c1d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/analyzer/write_test
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn drift_detects_unsatisfied_criteria()`

# Calls

- [write_test](../../../../functions/src/core/analyzer/write_test.md)
- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
