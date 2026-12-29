---
type: Rust Function
title: should_skip_apex_false_when_no_apex_dir
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L836-L840
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f1edb47accc6f2e0ec32d827258129708728b5db10b92f6e2053fa2265345169
x-okf-rs-body-hash: sha256:b1dc5438a5aa64634a426e79750aa7f6074178769bd31dc43fe3c94438980b20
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

`fn should_skip_apex_false_when_no_apex_dir()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
