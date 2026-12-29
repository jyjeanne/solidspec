---
type: Rust Function
title: detect_completion_glob_requires_matching_file
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L940-L963
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:41d21a1775c5b13bdb62697e92386dc1a20e0c3709cfdb7a2f6f024f92d96404
x-okf-rs-body-hash: sha256:db743377bbf230906b7f0b26b6d96062f47bac70e2f7a24b845156c4ac30aa3b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn detect_completion_glob_requires_matching_file()`

# Calls

- [new](../../../../functions/src/core/artifact_graph/ArtifactGraph/new.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
