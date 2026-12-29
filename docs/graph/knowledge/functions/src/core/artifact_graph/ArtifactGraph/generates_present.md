---
type: Rust Method
title: generates_present
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L221-L249
x-okf-rs-fingerprint: sha256:83cfdbe5cd1b02c27eb7a1b0fd2a145ffa6568d64d9d89183c23841af749072b
x-okf-rs-body-hash: sha256:22f70e1cdb6ad0d6f8b56186a68a669de50dc68bb47513ce97982ef1ace599d5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/glob_matches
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

`pub fn generates_present(node: &ArtifactNode, feature_dir: &Path) -> bool`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [glob_matches](../../../../../functions/src/core/artifact_graph/glob_matches.md)

# Called by

- [detect_completion](../../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [should_skip](../../../../../functions/src/core/pipeline/should_skip.md)
