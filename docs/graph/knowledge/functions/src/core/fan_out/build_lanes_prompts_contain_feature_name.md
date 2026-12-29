---
type: Rust Function
title: build_lanes_prompts_contain_feature_name
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1177-L1197
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:da061a5553d3a5c7f8a5288ff73fc4ccddf0f4d4fcfe60b82ea5c19f84aac54e
x-okf-rs-body-hash: sha256:b078d993542fe96c9bb171d9c8bc1993923009aea9b904339b5510f2abc3872a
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

`fn build_lanes_prompts_contain_feature_name()`

# Calls

- [default](../../../../functions/src/config/FanOutConfig/default/default.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
