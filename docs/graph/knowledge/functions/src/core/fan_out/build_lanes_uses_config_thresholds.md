---
type: Rust Function
title: build_lanes_uses_config_thresholds
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1157-L1174
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:cd60b585edb11a41723ad4c12ee11093c230cecbf6d7f00177476bcced1d19dd
x-okf-rs-body-hash: sha256:9f11a6e529634f85f7da4f0436266c6199127e53d607601ff58b929b7b784800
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

`fn build_lanes_uses_config_thresholds()`

# Calls

- [default](../../../../functions/src/config/FanOutConfig/default/default.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
