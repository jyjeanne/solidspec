---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/cli/status.rs#L8-L106
x-okf-rs-fingerprint: sha256:9570caaf9d5e48f7ef3c06cf463829b7eca1cdccb5417a470b68642979f4ebb9
x-okf-rs-body-hash: sha256:4bd0c4f67867255a74f401badcf05aa12ccee3bc3545eb20e3ee241578b5b5d8
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/load_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/detect_completion
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/compute_states
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/is_intent_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/compute_drift
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/ux/Step/display
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/next_step_hint
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/first_ready
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, schema_name: &str) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [load_graph](../../../../functions/src/core/schema/load_graph.md)
- [detect_completion](../../../../functions/src/core/artifact_graph/ArtifactGraph/detect_completion.md)
- [compute_states](../../../../functions/src/core/artifact_graph/ArtifactGraph/compute_states.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
- [is_intent_schema](../../../../functions/src/core/schema/is_intent_schema.md)
- [compute_drift](../../../../functions/src/core/analyzer/compute_drift.md)
- [display](../../../../functions/src/cli/ux/Step/display.md)
- [next_step_hint](../../../../functions/src/core/pipeline/next_step_hint.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
