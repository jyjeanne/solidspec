---
type: Rust Function
title: all_tasks_checked
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L253-L256
x-okf-rs-fingerprint: sha256:8eb2266aa49cd9cfdf190b23b6915ff606f232179ed10ce612204d614087864d
x-okf-rs-body-hash: sha256:91594aaa6bf229e1d995aa1e38d4c8ea8df9a71726650a6fb10119784f12c1ce
x-okf-rs-relationships:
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

# Called by

- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [apex_finished](../../../../functions/src/core/artifact_graph/apex_finished.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
