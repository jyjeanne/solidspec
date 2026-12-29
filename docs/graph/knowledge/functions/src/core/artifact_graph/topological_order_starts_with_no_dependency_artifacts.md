---
type: Rust Function
title: topological_order_starts_with_no_dependency_artifacts
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L669-L673
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a42cd59ae5cf44504eb8f2635e9341c3e3a8d8eb907a712414e7d9dc11b0d2be
x-okf-rs-body-hash: sha256:d4db6862025e661520c62fae22e4c063897f9acb0cc032129fc99dd2c9c7c714
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn topological_order_starts_with_no_dependency_artifacts()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
