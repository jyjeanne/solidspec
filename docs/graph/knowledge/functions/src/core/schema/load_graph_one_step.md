---
type: Rust Function
title: load_graph_one_step
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L564-L571
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e5fabc5bc385dc6ecdcd73684b4747708af86dea8f2bbe5e0d908d13ec19952e
x-okf-rs-body-hash: sha256:89ad8bdb77f37efbb0e95e9a80776a27e6180a90b841f4b8aec78b7d4daac570
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/load_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn load_graph_one_step()`

# Calls

- [load_graph](../../../../functions/src/core/schema/load_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
