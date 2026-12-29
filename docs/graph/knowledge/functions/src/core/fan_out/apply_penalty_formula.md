---
type: Rust Function
title: apply_penalty_formula
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L199-L202
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:9a7558ffca87211135d5091e8b34b930150d6379347361424caf04d1273be7e3
x-okf-rs-body-hash: sha256:83cb8e1fe0b75f5d510769bf57f7dbb5fae3d16ee7a2a6b4506fbeb7bbd5dd81
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/penalty_weight
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/lane_findings_from_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/penalty_formula_two_high_findings_scores_90
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/penalty_formula_no_findings_scores_100
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/penalty_formula_mixed_severities
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/penalty_formula_clamped_at_zero
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn apply_penalty_formula(findings: &[FanOutFinding]) -> u8`

# Calls

- [penalty_weight](../../../../functions/src/core/fan_out/penalty_weight.md)

# Called by

- [lane_findings_from_report](../../../../functions/src/core/fan_out/lane_findings_from_report.md)
- [penalty_formula_two_high_findings_scores_90](../../../../functions/src/core/fan_out/penalty_formula_two_high_findings_scores_90.md)
- [penalty_formula_no_findings_scores_100](../../../../functions/src/core/fan_out/penalty_formula_no_findings_scores_100.md)
- [penalty_formula_mixed_severities](../../../../functions/src/core/fan_out/penalty_formula_mixed_severities.md)
- [penalty_formula_clamped_at_zero](../../../../functions/src/core/fan_out/penalty_formula_clamped_at_zero.md)
