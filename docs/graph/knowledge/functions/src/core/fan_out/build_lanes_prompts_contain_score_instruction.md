---
type: Rust Function
title: build_lanes_prompts_contain_score_instruction
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1200-L1215
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f85c4bd67ef40d1ca297a138747ce90553f0c432c1f490fbdf79ca8565bc1215
x-okf-rs-body-hash: sha256:c78fd4c81c609cdec325b241c831822df780e012ef30aba93bc1b4b1776f6e18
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

`fn build_lanes_prompts_contain_score_instruction()`

# Calls

- [default](../../../../functions/src/config/FanOutConfig/default/default.md)
- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
