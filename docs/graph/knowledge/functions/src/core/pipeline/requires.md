---
type: Rust Function
title: requires
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L286-L292
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1bbb8a1b8f7e9bce95a4e2549df2558ef9de5f841f7809d1ded08e829403e92d
x-okf-rs-body-hash: sha256:2e7b3754d0fc90f633794c37bc491ad12224d1870ec7075ca9d7fecce1b2c400
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/requires
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/requires
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn requires(graph: &ArtifactGraph, id: &str, other: &str) -> bool`

# Calls

- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
- [requires](../../../../functions/src/core/pipeline/requires.md)

# Called by

- [phases_for_graph](../../../../functions/src/core/pipeline/phases_for_graph.md)
- [requires](../../../../functions/src/core/pipeline/requires.md)
