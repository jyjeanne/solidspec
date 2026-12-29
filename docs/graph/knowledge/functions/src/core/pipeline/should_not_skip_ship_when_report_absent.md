---
type: Rust Function
title: should_not_skip_ship_when_report_absent
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L664-L668
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f8ab7caf505e6c8a748df7e453c063a68ac8cd50fb24404378e07c907e0313ac
x-okf-rs-body-hash: sha256:bdcc9f71255bde772c8455bee5936d328fa9cf0a2a9e9a4dd3cecea3f78f882e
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

`fn should_not_skip_ship_when_report_absent()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
