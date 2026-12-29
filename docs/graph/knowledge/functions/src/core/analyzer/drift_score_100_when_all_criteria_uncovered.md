---
type: Rust Function
title: drift_score_100_when_all_criteria_uncovered
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/analyzer.rs#L848-L870
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f2c5013bef1a46eeb34f3504dfe1a3745229890e25e0c0ac6237c5544ecc8ef9
x-okf-rs-body-hash: sha256:f299e7c3f0b558319c615f331c57e1c8e22d0d3909c44dddefb115583078c1fb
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

`fn drift_score_100_when_all_criteria_uncovered()`

# Calls

- [write_test](../../../../functions/src/core/analyzer/write_test.md)
- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
