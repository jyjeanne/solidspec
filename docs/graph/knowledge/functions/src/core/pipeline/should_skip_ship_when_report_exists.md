---
type: Rust Function
title: should_skip_ship_when_report_exists
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L655-L661
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:252db5d3a8c9bd8bc5bcf6ee7f380e0bcf0102cedfc8b81453d122d761d0d5c7
x-okf-rs-body-hash: sha256:6c7ea36858cc71ffcae293071876adffb7ef67b9c739907a7fc0add5f95a2f21
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn should_skip_ship_when_report_exists()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
