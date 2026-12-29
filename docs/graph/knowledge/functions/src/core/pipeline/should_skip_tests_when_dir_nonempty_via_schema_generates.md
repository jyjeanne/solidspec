---
type: Rust Function
title: should_skip_tests_when_dir_nonempty_via_schema_generates
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L892-L906
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:41a4b61ff7efcfe7a7584577c0b19de322c18d679b57fbe1026466d0a3ac8901
x-okf-rs-body-hash: sha256:cf3d24d16519d8265744ff811d3479af7ab8efcc05f7aa94b9a3ead3dea60518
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

`fn should_skip_tests_when_dir_nonempty_via_schema_generates()`

# Calls

- [graph_for](../../../../functions/src/core/pipeline/graph_for.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
