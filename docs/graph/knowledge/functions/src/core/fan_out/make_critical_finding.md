---
type: Rust Function
title: make_critical_finding
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1237-L1244
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:622a998b9ce25ff8fd25b7b9b2ae3a334c04f1b3d126723a9c676dd91b904d43
x-okf-rs-body-hash: sha256:0697e175019e501b5fc618d9e99f3e9c0d3af418ec21b65988c888f142f69b4e
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/critical_finding_in_security_lane_always_holds
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn make_critical_finding(lane: &'static str) -> FanOutFinding`

# Called by

- [critical_finding_in_security_lane_always_holds](../../../../functions/src/core/fan_out/critical_finding_in_security_lane_always_holds.md)
