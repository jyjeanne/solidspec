---
type: Rust Function
title: build_lanes_uses_default_agent_when_no_override
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1123-L1135
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d989ecdbedcf07a56cbfc9b221c8b1ab8056444806bc805b1b7071170eb54ad8
x-okf-rs-body-hash: sha256:b78f1d210b3f7603737234d83ef23a0efea38caf95fa619c66d09fce6438034e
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

`fn build_lanes_uses_default_agent_when_no_override()`

# Calls

- [default](../../../../functions/src/config/FanOutConfig/default/default.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
