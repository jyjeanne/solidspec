---
type: Rust Function
title: lane_prompt
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L300-L328
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1f87104d8765182886837eee0069ffcbac40e543470cb77e726743f087654976
x-okf-rs-body-hash: sha256:2e4904e70efaa2737754a606e5416ac21088b95f950d7d161396e8086c27b378
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/fan_out/build_lanes
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn lane_prompt(feat: &str, spec: &LaneSpec) -> String`

# Called by

- [build_lanes](../../../../functions/src/core/fan_out/build_lanes.md)
