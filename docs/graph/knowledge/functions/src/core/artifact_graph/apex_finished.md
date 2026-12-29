---
type: Rust Function
title: apex_finished
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L261-L268
x-okf-rs-fingerprint: sha256:7767d7319c2ac875602537bec04e1d53abdd2d359be74f7db0240f7abf5abb2e
x-okf-rs-body-hash: sha256:93339abffc6c1eb308831edac4f0a96af3b55fe6aa6053c52e632753deac5c21
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/all_tasks_checked
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn apex_finished(feature_dir: &Path) -> bool`

# Calls

- [all_tasks_checked](../../../../functions/src/core/artifact_graph/all_tasks_checked.md)

# Called by

- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
