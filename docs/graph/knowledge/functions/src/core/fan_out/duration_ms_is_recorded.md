---
type: Rust Function
title: duration_ms_is_recorded
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L980-L993
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:25bd87211da2908914f150e2f7fa0cf17f7fea43621e8af5010cd47f5115a5a0
x-okf-rs-body-hash: sha256:b23b30e3b8306ef4374099eca9c7d574cda885edc43a0e7dcbb45fe391f96c1b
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

`fn duration_ms_is_recorded()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
