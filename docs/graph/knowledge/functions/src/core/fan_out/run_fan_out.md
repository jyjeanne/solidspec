---
type: Rust Function
title: run_fan_out
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L549-L575
x-okf-rs-fingerprint: sha256:512a597d78a831ff4dfc7406ea09b37e0c66367b327b18dafebd08cd68eca838
x-okf-rs-body-hash: sha256:9031e08b7f0bb8e0fbb8cc7561182c9f037bafa4845f6de725b036825c45afa0
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/fan_out/run_lane
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/print_lane_result
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/ship/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run_fan_out( lanes: Vec<ReviewLane>, feature_dir: PathBuf, project_root: PathBuf, no_agent: bool, timeout_secs: u64, ) -> Vec<LaneResult>`

# Calls

- [run_lane](../../../../functions/src/core/fan_out/run_lane.md)
- [print_lane_result](../../../../functions/src/core/fan_out/print_lane_result.md)

# Called by

- [run](../../../../functions/src/cli/ship/run.md)
