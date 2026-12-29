---
type: Rust Function
title: apex_driven_converts_to_valid_graph
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L464-L469
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:91dfaecaab6aed32625b5bae95054ce96b09ebdde3a46c4f3ee9cf280c2c1f58
x-okf-rs-body-hash: sha256:87f54a33f99ff137fc271bfeeb91643e1552309ae5dfd1e72aabcf0f0097b551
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

`fn apex_driven_converts_to_valid_graph()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
