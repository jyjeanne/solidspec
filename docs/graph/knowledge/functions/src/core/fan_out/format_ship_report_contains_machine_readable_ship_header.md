---
type: Rust Function
title: format_ship_report_contains_machine_readable_ship_header
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L1435-L1441
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f8cd1106d06dce442e401fe5dc73c7d23b95818ad4115a2a2b4f8117deec0c55
x-okf-rs-body-hash: sha256:1cbaf81a981a5c5983a0b2017ca61776f073caedb1f757b891cfea3563879355
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/aggregate_results
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/report/format_ship_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/make_done_result
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn format_ship_report_contains_machine_readable_ship_header()`

# Calls

- [aggregate_results](../../../../functions/src/core/fan_out/aggregate_results.md)
- [format_ship_report](../../../../functions/src/core/fan_out/report/format_ship_report.md)
- [make_done_result](../../../../functions/src/core/fan_out/make_done_result.md)
