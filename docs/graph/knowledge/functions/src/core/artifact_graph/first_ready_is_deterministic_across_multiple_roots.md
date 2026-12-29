---
type: Rust Function
title: first_ready_is_deterministic_across_multiple_roots
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L723-L729
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a007654815baeb274b56fb6855578b778efcaeb0d662864f9684c1d0e54b9bcb
x-okf-rs-body-hash: sha256:c3427019d70e422e813bae18bb20808fbee61fe5e1ea2915c7cf122e993572d2
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/two_root_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/compute_states
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/first_ready
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn first_ready_is_deterministic_across_multiple_roots()`

# Calls

- [two_root_graph](../../../../functions/src/core/artifact_graph/two_root_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
