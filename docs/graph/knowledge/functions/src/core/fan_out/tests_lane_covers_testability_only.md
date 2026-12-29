---
type: Rust Function
title: tests_lane_covers_testability_only
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L953-L977
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:77ad66cc2d805913111f2e34f74beadc534e349f824d852748d255a23f0cf582
x-okf-rs-body-hash: sha256:7c17c5f2871aef032e7f0e30a383d1634654c1e5571b83adb073c91bafd59ea5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/make_lane
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/run_lane_no_agent
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn tests_lane_covers_testability_only()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
