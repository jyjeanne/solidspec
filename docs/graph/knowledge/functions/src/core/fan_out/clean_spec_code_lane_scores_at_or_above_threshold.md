---
type: Rust Function
title: clean_spec_code_lane_scores_at_or_above_threshold
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L901-L919
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:89a17c8e8bbf98e312a6007b55722565570325d89e145f1a37c0cd1cab2840c8
x-okf-rs-body-hash: sha256:9fa32b0bbc19f7d21e8d5d051c685bb07a85a95b8e55988d79e23d36319e871c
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

`fn clean_spec_code_lane_scores_at_or_above_threshold()`

# Calls

- [make_lane](../../../../functions/src/core/fan_out/make_lane.md)
- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
