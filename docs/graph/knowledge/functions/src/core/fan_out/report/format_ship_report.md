---
type: Rust Function
title: format_ship_report
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:15:05Z"
x-okf-rs-source: src/core/fan_out/report.rs#L7-L68
x-okf-rs-fingerprint: sha256:d2592c430c4198c335b6d7082c49681f65e59d597d90224901014d20f168f98b
x-okf-rs-body-hash: sha256:47be2aca11187bb4cae676a1e49714d7157ab19d34ea82a2acced4510cc20115
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/format_ship_report_contains_machine_readable_hold_header
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/format_ship_report_contains_machine_readable_ship_header
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_ship_report(report: &ShipReport) -> String`

# Called by

- [run](../../../../../functions/src/cli/ship/run.md)
- [format_ship_report_contains_machine_readable_hold_header](../../../../../functions/src/core/fan_out/format_ship_report_contains_machine_readable_hold_header.md)
- [format_ship_report_contains_machine_readable_ship_header](../../../../../functions/src/core/fan_out/format_ship_report_contains_machine_readable_ship_header.md)
