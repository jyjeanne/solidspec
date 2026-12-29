---
type: Rust Function
title: run_lane_with_agent
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L480-L525
x-okf-rs-fingerprint: sha256:18d619cb306699f33418dcd6bffd49960b7c6f98be4dd3a2b1f9c2cc446dd1dd
x-okf-rs-body-hash: sha256:14dc2a15622516af2f5abaea46c30713c58794bf1337e7c4d2b90f8c44f0d652
x-okf-rs-relationships:
  calls:
  - target: functions/src/agents/invoker/invoke_agent_with_prompt
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/parse_findings_from_output
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/fan_out/extract_score
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/run_lane
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run_lane_with_agent( lane: &ReviewLane, project_root: &Path, timeout_secs: u64, ) -> LaneResult`

# Calls

- [invoke_agent_with_prompt](../../../../functions/src/agents/invoker/invoke_agent_with_prompt.md)
- [parse_findings_from_output](../../../../functions/src/core/fan_out/parse_findings_from_output.md)
- [extract_score](../../../../functions/src/core/fan_out/extract_score.md)

# Called by

- [run_lane](../../../../functions/src/core/fan_out/run_lane.md)
