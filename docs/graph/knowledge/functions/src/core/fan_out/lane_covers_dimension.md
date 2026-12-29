---
type: Rust Function
title: lane_covers_dimension
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L169-L180
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:94410ef5e164b2ab453e6bf2778f2755009425475707a4509fe90106ef996e6b
x-okf-rs-body-hash: sha256:fb8084e3f017b30ac3ee3e6be2eb04ea44b55526d5a79de99589712b54fa6cf6
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/lane_findings_from_report
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn lane_covers_dimension(lane_id: &str, dim: &Dimension) -> bool`

# Called by

- [lane_findings_from_report](../../../../functions/src/core/fan_out/lane_findings_from_report.md)
