---
type: Rust Function
title: compute_states_shows_blocked_when_deps_missing
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L773-L785
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e39b32be537321c65caa8b08e218d0bf30a0f32010bc7ca489202b18c9c80277
x-okf-rs-body-hash: sha256:cc4cf151b8199d04d83f20523b9aebdec8ca1366dab48a787298a9ed209a9378
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/compute_states
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn compute_states_shows_blocked_when_deps_missing()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
