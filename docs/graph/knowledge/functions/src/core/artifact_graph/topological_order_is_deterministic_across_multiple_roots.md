---
type: Rust Function
title: topological_order_is_deterministic_across_multiple_roots
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L709-L720
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:238a6bb8aeb959d9957138658d285007d0a60419cd41cf7e75e02b221b3fbdb2
x-okf-rs-body-hash: sha256:909c4f2cb9a4962ab5dc70c99fb3208a3a7196b78c66492f9055671b28fc3a2b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/two_root_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn topological_order_is_deterministic_across_multiple_roots()`

# Calls

- [two_root_graph](../../../../functions/src/core/artifact_graph/two_root_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
