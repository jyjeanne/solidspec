---
type: Rust Function
title: extract_score
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L377-L381
x-okf-rs-fingerprint: sha256:3f84ae7ab0120f83b5b6624c08736ef77eb369a1cfb1d16fabe814fea42a3f37
x-okf-rs-body-hash: sha256:4fec845d69dab07ca4dc32167dcb1a1a7750ee78dbb79326f69499d16a3a0af8
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/run_lane_with_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score_parses_score_line
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score_takes_last_score_line
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score_clamps_over_100
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score_score_100_is_not_clamped
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score_is_none_without_a_score_line
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/markdown_around_labels_does_not_hide_a_finding
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn extract_score(stdout: &str) -> Option<u8>`

# Called by

- [run_lane_with_agent](../../../../functions/src/core/fan_out/run_lane_with_agent.md)
- [extract_score_parses_score_line](../../../../functions/src/core/fan_out/extract_score_parses_score_line.md)
- [extract_score_takes_last_score_line](../../../../functions/src/core/fan_out/extract_score_takes_last_score_line.md)
- [extract_score_clamps_over_100](../../../../functions/src/core/fan_out/extract_score_clamps_over_100.md)
- [extract_score_score_100_is_not_clamped](../../../../functions/src/core/fan_out/extract_score_score_100_is_not_clamped.md)
- [extract_score_is_none_without_a_score_line](../../../../functions/src/core/fan_out/extract_score_is_none_without_a_score_line.md)
- [markdown_around_labels_does_not_hide_a_finding](../../../../functions/src/core/fan_out/markdown_around_labels_does_not_hide_a_finding.md)
