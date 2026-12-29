---
type: Rust Function
title: refactor_finished
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/tdd.rs#L251-L255
x-okf-rs-fingerprint: sha256:da2efccbfc28dfa7e4657df1ffc1472a4374777a36d52b04b5d08c43d48ba7c8
x-okf-rs-body-hash: sha256:8f36f03a3f046206a0225b19b7da73df628e0f78cffab41f8732552df1cb1915
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/tdd_refactor/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_is_finished_only_once_the_scaffold_is_filled_in
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn refactor_finished(feature_dir: &Path) -> bool`

# Called by

- [run](../../../../functions/src/cli/tdd_refactor/run.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [should_skip](../../../../functions/src/core/pipeline/should_skip.md)
- [refactor_is_finished_only_once_the_scaffold_is_filled_in](../../../../functions/src/core/tdd/refactor_is_finished_only_once_the_scaffold_is_filled_in.md)
