---
type: Rust Method
title: new
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L62-L87
x-okf-rs-fingerprint: sha256:866f0dcd44eebe04a84624193206be3c2e737279dab117601325ad7cf8c159a6
x-okf-rs-body-hash: sha256:d1c1d4bd412a4bd271b9955f99010cf04f05e68ea308a1091ad42e0d6ff0de0d
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/artifact_graph/spec_driven_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/two_root_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/detect_completion_glob_requires_matching_file
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/detect_completion_glob_in_subdirectory
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/duplicate_artifact_id_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/unknown_dependency_errors
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn new(nodes: Vec<ArtifactNode>) -> Result<Self, String>`

# Called by

- [spec_driven_graph](../../../../../functions/src/core/artifact_graph/spec_driven_graph.md)
- [two_root_graph](../../../../../functions/src/core/artifact_graph/two_root_graph.md)
- [detect_completion_glob_requires_matching_file](../../../../../functions/src/core/artifact_graph/detect_completion_glob_requires_matching_file.md)
- [detect_completion_glob_in_subdirectory](../../../../../functions/src/core/artifact_graph/detect_completion_glob_in_subdirectory.md)
- [duplicate_artifact_id_errors](../../../../../functions/src/core/artifact_graph/duplicate_artifact_id_errors.md)
- [unknown_dependency_errors](../../../../../functions/src/core/artifact_graph/unknown_dependency_errors.md)
- [into_graph](../../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
