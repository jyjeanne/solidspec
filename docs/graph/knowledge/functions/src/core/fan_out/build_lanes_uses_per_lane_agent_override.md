---
type: Rust Function
title: build_lanes_uses_per_lane_agent_override
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1138-L1154
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:5a8b5662185ed78878daa8159375d610da827837df8c685ebb4582ae15c934a6
x-okf-rs-body-hash: sha256:1435d7b1b8617060c6dbb95911299dd4c96f73f39e76343548e00f86793978d1
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/FanOutConfig/default/default
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/fan_out/build_lanes
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn build_lanes_uses_per_lane_agent_override()`

# Calls

- [default](../../../../functions/src/config/FanOutConfig/default/default.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
