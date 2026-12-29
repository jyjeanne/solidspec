---
type: Rust Function
title: two_root_graph
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L681-L706
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:0745701daa3d21926bfae48b79a9f759fc231ee4108a893185e460d73eac140f
x-okf-rs-body-hash: sha256:66eb8b7d11dba267e9f623356e6c98b0972620adca778c092fdb69888c7df5bf
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/core/artifact_graph/topological_order_is_deterministic_across_multiple_roots
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn two_root_graph() -> ArtifactGraph`

# Calls

- [new](../../../../functions/src/core/artifact_graph/ArtifactGraph/new.md)

# Called by

- [topological_order_is_deterministic_across_multiple_roots](../../../../functions/src/core/artifact_graph/topological_order_is_deterministic_across_multiple_roots.md)
- [first_ready_is_deterministic_across_multiple_roots](../../../../functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots.md)
