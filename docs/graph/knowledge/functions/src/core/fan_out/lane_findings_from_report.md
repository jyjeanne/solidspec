---
type: Rust Function
title: lane_findings_from_report
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L140-L158
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b31c93b74c1c484082ee2db1b02d1573e3b320f60b84442cef484c4e92cdff28
x-okf-rs-body-hash: sha256:ec557a1fde9b1be6191aacb315f120475fdefa07fcee19af10e4bd22fc9e0fb1
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/lane_covers_dimension
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/apply_penalty_formula
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/score_from_heuristics
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn lane_findings_from_report( lane_id: &'static str, report: &review::ReviewReport, ) -> (u8, Vec<FanOutFinding>)`

# Calls

- [lane_covers_dimension](../../../../functions/src/core/fan_out/lane_covers_dimension.md)
- [apply_penalty_formula](../../../../functions/src/core/fan_out/apply_penalty_formula.md)

# Called by

- [score_from_heuristics](../../../../functions/src/core/fan_out/score_from_heuristics.md)
