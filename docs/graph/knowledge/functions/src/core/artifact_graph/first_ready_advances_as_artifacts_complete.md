---
type: Rust Function
title: first_ready_advances_as_artifacts_complete
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L739-L754
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:a01cf940fd83c9af685ea645865da8550c63493839a312e5bcf003473ea3c284
x-okf-rs-body-hash: sha256:9109d03e9334953663f140227ce964c166e83caaa360b478e678c85daa33dda2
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
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn first_ready_advances_as_artifacts_complete()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
