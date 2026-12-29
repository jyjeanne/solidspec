---
type: Rust Function
title: first_ready_is_none_when_everything_is_done
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L757-L762
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:84520e384e25835ae9626e29dd5901bcfdbf13d77b6ff48316b74c679fdb0e67
x-okf-rs-body-hash: sha256:0a213d9ffe475bf21ae0a3f8c9181c5a8e94c910bf3b3929b0e832d8139b74de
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

`fn first_ready_is_none_when_everything_is_done()`

# Calls

- [spec_driven_graph](../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
