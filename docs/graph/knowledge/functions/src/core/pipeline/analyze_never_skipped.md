---
type: Rust Function
title: analyze_never_skipped
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L636-L640
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:b180cb1701c5ada1524e75bff36ac5a945d05933275d6f7db648901e54d7aba3
x-okf-rs-body-hash: sha256:9ab2b01908883f6f17b7634ae047ce14035b066169f77e7bf5330b18067b3572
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

`fn analyze_never_skipped()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
