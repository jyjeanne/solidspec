---
type: Rust Function
title: make_done_result
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1219-L1235
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:02935f77d7cc2fc7ef99077f45750cb602718c77e4f8121e36c6247fc88bb209
x-okf-rs-body-hash: sha256:f3aec27d2393c0d2d6a4aa96186857cbaf26a1078ad8851f611ae5aa7b2d39b0
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/critical_finding_in_security_lane_always_holds
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/format_ship_report_contains_machine_readable_hold_header
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/all_lanes_pass_returns_ship
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/one_lane_below_threshold_returns_hold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/timed_out_lane_returns_hold
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/ignore_timeout_uses_partial_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/format_ship_report_contains_machine_readable_ship_header
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn make_done_result( lane_id: &'static str, label: &'static str, score: u8, threshold: u8, ) -> LaneResult`

# Called by

- [critical_finding_in_security_lane_always_holds](../../../../functions/src/core/fan_out/critical_finding_in_security_lane_always_holds.md)
- [format_ship_report_contains_machine_readable_hold_header](../../../../functions/src/core/fan_out/format_ship_report_contains_machine_readable_hold_header.md)
- [all_lanes_pass_returns_ship](../../../../functions/src/core/fan_out/all_lanes_pass_returns_ship.md)
- [one_lane_below_threshold_returns_hold](../../../../functions/src/core/fan_out/one_lane_below_threshold_returns_hold.md)
- [timed_out_lane_returns_hold](../../../../functions/src/core/fan_out/timed_out_lane_returns_hold.md)
- [ignore_timeout_uses_partial_results](../../../../functions/src/core/fan_out/ignore_timeout_uses_partial_results.md)
- [format_ship_report_contains_machine_readable_ship_header](../../../../functions/src/core/fan_out/format_ship_report_contains_machine_readable_ship_header.md)
