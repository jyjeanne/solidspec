---
type: Rust Function
title: schema_converts_to_valid_graph
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L273-L278
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:c1fa888efa6cf0f265e66b07f5ae38ff41fa458f97abcec279b802074a07a9fa
x-okf-rs-body-hash: sha256:b66fcc30f0654d86c654d02b140abe59e43d615fe5cb00a4049937d7257abbc3
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn schema_converts_to_valid_graph()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
