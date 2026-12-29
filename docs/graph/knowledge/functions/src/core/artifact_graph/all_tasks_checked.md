---
type: Rust Function
title: all_tasks_checked
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L253-L256
x-okf-rs-fingerprint: sha256:cdebb9c673d2d36f62aeb6412fced09f2ff31146c7d4c6d6c1570ca68ffc6b86
x-okf-rs-body-hash: sha256:200ab4a8806f4f09dbd5c9dc7ffd1693575d75cf238c184780efacef68a29e5b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/apex_finished
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn all_tasks_checked(feature_dir: &Path) -> bool`

# Calls

- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)

# Called by

- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [apex_finished](../../../../functions/src/core/artifact_graph/apex_finished.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
