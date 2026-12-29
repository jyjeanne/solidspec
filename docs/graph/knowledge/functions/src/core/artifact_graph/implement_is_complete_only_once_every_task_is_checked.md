---
type: Rust Function
title: implement_is_complete_only_once_every_task_is_checked
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L848-L877
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e57e31db6ccaf174f5af75c1f94f6476275554ff5c06ab61b9968b8bdd304ecf
x-okf-rs-body-hash: sha256:51f694dcf81014559558316f387eca1e6a83d258970545ab36417514348c3b6d
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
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

`fn implement_is_complete_only_once_every_task_is_checked()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
