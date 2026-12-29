---
type: Rust Function
title: run_lane
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L530-L542
x-okf-rs-fingerprint: sha256:2140d025ec85a448c2c0701be9340a75a03ded03c61133f9e9d7fb82a4b90491
x-okf-rs-body-hash: sha256:09a352c3ac18ea5a5b1bfcda1dd5bbada2d2888829b9b193e430db7c716ebd0a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/run_lane_no_agent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/run_lane_with_agent
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/run_fan_out
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run_lane( lane: ReviewLane, feature_dir: &Path, project_root: &Path, no_agent: bool, timeout_secs: u64, ) -> LaneResult`

# Calls

- [run_lane_no_agent](../../../../functions/src/core/fan_out/run_lane_no_agent.md)
- [run_lane_with_agent](../../../../functions/src/core/fan_out/run_lane_with_agent.md)

# Called by

- [run_fan_out](../../../../functions/src/core/fan_out/run_fan_out.md)
