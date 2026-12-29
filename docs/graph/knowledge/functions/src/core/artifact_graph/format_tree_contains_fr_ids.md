---
type: Rust Function
title: format_tree_contains_fr_ids
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L1144-L1153
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:dd6b991e9f0990eb4a793738bfda6a8fb36a41db396f360b0f765c7f345bf2c5
x-okf-rs-body-hash: sha256:51139aa225259e82d4daf169e6fd24989d9accdf49f75552184b916be1874e94
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/format_tree
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn format_tree_contains_fr_ids()`

# Calls

- [build_trace_graph](../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [format_tree](../../../../functions/src/core/artifact_graph/TraceGraph/format_tree.md)
