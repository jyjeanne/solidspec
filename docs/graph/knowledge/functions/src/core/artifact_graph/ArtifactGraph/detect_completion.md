---
type: Rust Method
title: detect_completion
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L194-L215
x-okf-rs-fingerprint: sha256:7403a179fa9fb45c32daa629859f69c7e44c2a1a54e1d4c742967bfafa84f236
x-okf-rs-body-hash: sha256:844edd1be039fb6d04933dfb27d0fe8066e4f9442e205feb0ed2d7b9f5295a55
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/generates_present
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/all_tasks_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/apex_finished
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/refactor_finished
    resolved_by: tree-sitter
    confidence: exact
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
  - target: functions/src/core/artifact_graph/detect_completion_finds_existing_files
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/detect_completion_empty_trailing_slash_dir_is_incomplete
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/detect_completion_nonempty_trailing_slash_dir_is_complete
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/detect_completion_glob_requires_matching_file
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/detect_completion_glob_in_subdirectory
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn detect_completion(&self, feature_dir: &Path) -> HashSet<String>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [generates_present](../../../../../functions/src/core/artifact_graph/ArtifactGraph/generates_present.md)
- [all_tasks_checked](../../../../../functions/src/core/artifact_graph/all_tasks_checked.md)
- [apex_finished](../../../../../functions/src/core/artifact_graph/apex_finished.md)
- [refactor_finished](../../../../../functions/src/core/tdd/refactor_finished.md)

# Called by

- [run](../../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../../functions/src/cli/status/run.md)
- [run](../../../../../functions/src/cli/tasks/run.md)
- [detect_completion_finds_existing_files](../../../../../functions/src/core/artifact_graph/detect_completion_finds_existing_files.md)
- [detect_completion_empty_trailing_slash_dir_is_incomplete](../../../../../functions/src/core/artifact_graph/detect_completion_empty_trailing_slash_dir_is_incomplete.md)
- [detect_completion_nonempty_trailing_slash_dir_is_complete](../../../../../functions/src/core/artifact_graph/detect_completion_nonempty_trailing_slash_dir_is_complete.md)
- [implement_is_complete_only_once_every_task_is_checked](../../../../../functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked.md)
- [ship_waits_for_every_code_writing_phase](../../../../../functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase.md)
- [detect_completion_glob_requires_matching_file](../../../../../functions/src/core/artifact_graph/detect_completion_glob_requires_matching_file.md)
- [detect_completion_glob_in_subdirectory](../../../../../functions/src/core/artifact_graph/detect_completion_glob_in_subdirectory.md)
