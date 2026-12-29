---
type: Rust Method
title: compute_states
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L166-L189
x-okf-rs-fingerprint: sha256:db1180c239735ecbf84cedf96f034ae95efc45817e468f7607aa6ca0007f6f37
x-okf-rs-body-hash: sha256:cfcb7932b361be378b26ad7851db002f81a6b39ba3e0635edeeca6830df29b2a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_on_fresh_project_is_the_root_artifact
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/first_ready_is_none_when_everything_is_done
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/compute_states_shows_blocked_when_deps_missing
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn compute_states(&self, completed: &HashSet<String>) -> HashMap<String, ArtifactState>`

# Called by

- [run](../../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../../functions/src/cli/status/run.md)
- [run](../../../../../functions/src/cli/tasks/run.md)
- [first_ready_is_deterministic_across_multiple_roots](../../../../../functions/src/core/artifact_graph/first_ready_is_deterministic_across_multiple_roots.md)
- [first_ready_on_fresh_project_is_the_root_artifact](../../../../../functions/src/core/artifact_graph/first_ready_on_fresh_project_is_the_root_artifact.md)
- [first_ready_advances_as_artifacts_complete](../../../../../functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete.md)
- [first_ready_is_none_when_everything_is_done](../../../../../functions/src/core/artifact_graph/first_ready_is_none_when_everything_is_done.md)
- [compute_states_shows_blocked_when_deps_missing](../../../../../functions/src/core/artifact_graph/compute_states_shows_blocked_when_deps_missing.md)
- [implement_is_complete_only_once_every_task_is_checked](../../../../../functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked.md)
- [ship_waits_for_every_code_writing_phase](../../../../../functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase.md)
