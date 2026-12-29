---
type: Rust Module
title: task_generator
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L1-L373
x-okf-rs-fingerprint: sha256:527bd7a6336f7a8e0ba11e77f4f625c3a08492660cb5c0e5c12366d286ca36c7
x-okf-rs-body-hash: sha256:f2e5a00ee9aa94a3584bffd52948b66bc56720d673eea9c424ca58d71cd432b8
x-okf-rs-relationships:
  imports:
  - target: external/super-spec-parser-parsedspec
    resolved_by: tree-sitter
    confidence: exact
  - target: external/super
    resolved_by: tree-sitter
    confidence: exact
  - target: external/crate-core-spec-parser-requirement-userstory
    resolved_by: tree-sitter
    confidence: exact
  member_of:
  - target: packages/solidspec
    resolved_by: tree-sitter
    confidence: exact
---

# Contains

- [is_pending_task](../../../functions/src/core/task_generator/is_pending_task.md)
- [is_completed_task](../../../functions/src/core/task_generator/is_completed_task.md)
- [is_task](../../../functions/src/core/task_generator/is_task.md)
- [count_tasks](../../../functions/src/core/task_generator/count_tasks.md)
- [TaskList](../../../classes/src/core/task_generator/TaskList.md)
- [Phase](../../../classes/src/core/task_generator/Phase.md)
- [Task](../../../classes/src/core/task_generator/Task.md)
- [format](../../../functions/src/core/task_generator/Task/format.md)
- [generate_tasks](../../../functions/src/core/task_generator/generate_tasks.md)
- [format_task_list](../../../functions/src/core/task_generator/format_task_list.md)
- [make_task](../../../functions/src/core/task_generator/make_task.md)
- [sample_spec](../../../functions/src/core/task_generator/sample_spec.md)
- [count_tasks_ignores_the_format_described_in_text](../../../functions/src/core/task_generator/count_tasks_ignores_the_format_described_in_text.md)
- [tasks_have_strict_format](../../../functions/src/core/task_generator/tasks_have_strict_format.md)
- [task_ids_are_sequential_zero_padded](../../../functions/src/core/task_generator/task_ids_are_sequential_zero_padded.md)
- [story_labels_only_in_story_phases](../../../functions/src/core/task_generator/story_labels_only_in_story_phases.md)
- [parallel_markers_present](../../../functions/src/core/task_generator/parallel_markers_present.md)
- [no_data_model_skips_schema_task](../../../functions/src/core/task_generator/no_data_model_skips_schema_task.md)
- [file_paths_included_in_entity_tasks](../../../functions/src/core/task_generator/file_paths_included_in_entity_tasks.md)
- [formatted_output_has_phases_and_checkpoints](../../../functions/src/core/task_generator/formatted_output_has_phases_and_checkpoints.md)

# Imports

- `super::spec_parser::ParsedSpec`
- `super::*`
- `crate::core::spec_parser::{Requirement, UserStory}`

# Member of

- [solidspec](../../../packages/solidspec.md)
