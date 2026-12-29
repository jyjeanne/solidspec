---
type: Rust Function
title: should_skip_apex_true_when_finish_exists
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L861-L868
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:03d7da0be54a8df0c66935ffb6b0e63232989f07582c1e79d7a3dccf19d0e7bd
x-okf-rs-body-hash: sha256:b578ac51b299cc3e69a42ea04df38e339c738bfc9903ede758bc314eca7856e1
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

`fn should_skip_apex_true_when_finish_exists()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
