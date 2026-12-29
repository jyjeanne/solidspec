---
type: Rust Function
title: ship_waits_for_every_code_writing_phase
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L880-L925
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:88ed779e46781ff1b6bb2b626600c9ed238d971a2742bdc936cab59232e008c6
x-okf-rs-body-hash: sha256:b14ea09fa176f581e78acaa32e646783d636015de87d0708733038fafd196b86
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/compute_states
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/first_ready
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn ship_waits_for_every_code_writing_phase()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
