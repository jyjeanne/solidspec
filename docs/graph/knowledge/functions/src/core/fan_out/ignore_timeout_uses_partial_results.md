---
type: Rust Function
title: ignore_timeout_uses_partial_results
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1312-L1333
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:3c0951e35917d079f835a92dd8e8b8bb7eab93ab0212524e364d349202e7ef44
x-okf-rs-body-hash: sha256:b35f5b8bcbf934244e824ab65735035b5bf6f6127f203b1b3144abfd509bb2f3
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/aggregate_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/make_done_result
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn ignore_timeout_uses_partial_results()`

# Calls

- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
