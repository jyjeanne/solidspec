---
type: Rust Function
title: should_skip_evidence_when_report_exists
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L671-L677
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:036f233110906fef19459b4532dac69271942ae14cf7cfe1c1cfb9b9f6ff2eba
x-okf-rs-body-hash: sha256:7d30b4a11af3fd2e9e48a791ee1c572646bc28e7ae2af44ba0b7b02cb574d72b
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

`fn should_skip_evidence_when_report_exists()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
