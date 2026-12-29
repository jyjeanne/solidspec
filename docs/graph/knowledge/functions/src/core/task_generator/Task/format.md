---
type: Rust Method
title: format
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T22:56:06Z"
x-okf-rs-source: src/core/task_generator.rs#L24-L32
x-okf-rs-fingerprint: sha256:abaad5d7034ba5d3fc2d73834a421c3d96e34dba4373bad190fea004b645a088
x-okf-rs-body-hash: sha256:583e3b226b9c916909f7dadda1be192dd000105d9c9b9a2fd232e447b430361a
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/task_generator/tasks_have_strict_format
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/format_task_list
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/story_labels_only_in_story_phases
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format(&self) -> String`

# Called by

- [tasks_have_strict_format](../../../../../functions/src/core/task_generator/tasks_have_strict_format.md)
- [format_task_list](../../../../../functions/src/core/task_generator/format_task_list.md)
- [story_labels_only_in_story_phases](../../../../../functions/src/core/task_generator/story_labels_only_in_story_phases.md)
