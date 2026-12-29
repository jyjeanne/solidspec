---
type: Rust Method
title: first_ready
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L154-L163
x-okf-rs-fingerprint: sha256:73dffc93b9e0ddadeb438068593c56fae5ab28ee8a863f1897f34010cb3571db
x-okf-rs-body-hash: sha256:27414c3e3481fd05f6cd460ecb864ff2472b883cc78553f92436243355d5cde7
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/phase_type
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_on_fresh_project_is_the_root_artifact
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_is_none_when_everything_is_done
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn first_ready(&self, states: &HashMap<String, ArtifactState>) -> Option<&ArtifactNode>`

# Calls

- [topological_order](../../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
- [phase_type](../../../../../functions/src/core/pipeline/phase_type.md)

# Called by

- [run](../../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../../functions/src/cli/status/run.md)
- [first_ready_advances_as_artifacts_complete](../../../../../functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete.md)
- [ship_waits_for_every_code_writing_phase](../../../../../functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase.md)
- [first_ready_is_deterministic_across_multiple_roots](../../../../../functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots.md)
- [first_ready_on_fresh_project_is_the_root_artifact](../../../../../functions/src/core/artifact_graph/first_ready_on_fresh_project_is_the_root_artifact.md)
- [first_ready_is_none_when_everything_is_done](../../../../../functions/src/core/artifact_graph/first_ready_is_none_when_everything_is_done.md)
- [implement_is_complete_only_once_every_task_is_checked](../../../../../functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked.md)
