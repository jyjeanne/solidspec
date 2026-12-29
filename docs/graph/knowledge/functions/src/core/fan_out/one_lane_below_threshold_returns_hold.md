---
type: Rust Function
title: one_lane_below_threshold_returns_hold
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1260-L1267
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:71ac9249525f8bca2a9add3b7f19cdae565b004458f42bcbf389569f3dc39fd1
x-okf-rs-body-hash: sha256:834861a9362e283c2bac32694e1ddb01913094a11263a164edc26dfc5fdaf837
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

`fn one_lane_below_threshold_returns_hold()`

# Calls

- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
