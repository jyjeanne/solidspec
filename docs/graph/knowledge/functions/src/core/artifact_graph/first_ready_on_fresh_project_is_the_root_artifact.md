---
type: Rust Function
title: first_ready_on_fresh_project_is_the_root_artifact
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L732-L736
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:fa5032ad825041340a203cabcbfe55b2b4e95ef5206306c0efecc02ed667820f
x-okf-rs-body-hash: sha256:a929a41fb37af8c76740b655ab40cb6aa7fc18f304e71f51d4cfbc41974961bc
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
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

`fn first_ready_on_fresh_project_is_the_root_artifact()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
