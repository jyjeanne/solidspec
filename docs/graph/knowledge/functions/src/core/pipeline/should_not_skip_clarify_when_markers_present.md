---
type: Rust Function
title: should_not_skip_clarify_when_markers_present
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L600-L609
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:7a20bbf6c3a269ec3287d794725c408e12e92e806b1e1ab13b7a3f5f56f99d22
x-okf-rs-body-hash: sha256:f3076528aba3bda93d881060c25903ccb92cf0e089833eba8da1591704300711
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

`fn should_not_skip_clarify_when_markers_present()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
