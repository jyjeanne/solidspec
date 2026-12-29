---
type: Rust Function
title: score_from_heuristics
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L104-L111
x-okf-rs-fingerprint: sha256:40499d04910afaea95d1e5739f287e96d8706022deadd4ae8a0e1426e2d8c138
x-okf-rs-body-hash: sha256:9143480d0cd8c401d947cf867b14a78ea14ee944981f0a293db81f3e839d3da4
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/review/preflight_review
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/lane_findings_from_report
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/run_lane_no_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/score_from_heuristics_returns_err_when_no_spec
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub(crate) fn score_from_heuristics( lane: &ReviewLane, feature_dir: &Path, project_root: &Path, ) -> Result<(u8, Vec<FanOutFinding>)>`

# Calls

- [preflight_review](../../../../functions/src/core/review/preflight_review.md)
- [lane_findings_from_report](../../../../functions/src/core/fan_out/lane_findings_from_report.md)

# Called by

- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
- [score_from_heuristics_returns_err_when_no_spec](../../../../functions/src/core/fan_out/score_from_heuristics_returns_err_when_no_spec.md)
