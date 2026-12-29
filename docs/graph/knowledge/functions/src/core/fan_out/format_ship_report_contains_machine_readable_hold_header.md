---
type: Rust Function
title: format_ship_report_contains_machine_readable_hold_header
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1410-L1432
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9e03817b98e810ba94dc587194113d4673662980d94368b272cea5a46ec89ad4
x-okf-rs-body-hash: sha256:aff227041194e637d8909a65569ebcb230a51103a23d1ac4a91ee253124a3e88
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/make_done_result
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/aggregate_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/report/format_ship_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn format_ship_report_contains_machine_readable_hold_header()`

# Calls

- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [format_ship_report](../../../../functions/src/core/fan_out/report/format_ship_report.md)
