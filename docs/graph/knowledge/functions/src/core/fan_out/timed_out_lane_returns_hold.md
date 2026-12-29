---
type: Rust Function
title: timed_out_lane_returns_hold
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1286-L1309
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:39069133ca1332af80e2e90f1b732d18f40345477b99ce247e94639eea90e7bc
x-okf-rs-body-hash: sha256:8365b69206f15f4569890582e62f44fe1df7aa84baf249fa40e708eb6ee89a53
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

`fn timed_out_lane_returns_hold()`

# Calls

- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
