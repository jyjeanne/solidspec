---
type: Rust Function
title: lane_config
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L331-L339
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1020fb0a40ffaa0641db24f01577f210700b0039dcecb5f067b54811b6d6e911
x-okf-rs-body-hash: sha256:52019b980e75573138a2b4608d7f0e1c5f6a56b207d5b94534653172327fb578
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/build_lanes
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn lane_config<'a>(config: &'a FanOutConfig, lane_id: &str) -> (Option<&'a str>, u8)`

# Called by

- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
