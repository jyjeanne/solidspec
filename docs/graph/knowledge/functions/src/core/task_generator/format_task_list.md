---
type: Rust Function
title: format_task_list
generated:
  by: okf-rs/0.9.0
  at: "2026-03-16T22:56:06Z"
x-okf-rs-source: src/core/task_generator.rs#L155-L186
x-okf-rs-fingerprint: sha256:637c2b4a72c48e3c382532c65de91522bd3eccdc5f8a7effbee81a9c200e44ee
x-okf-rs-body-hash: sha256:74498ac05374dcddb19512b40efee3f8613baa4851cceed201656c6472036682
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/Task/format
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/formatted_output_has_phases_and_checkpoints
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_task_list(tasks: &TaskList, feature_name: &str, branch_name: &str) -> String`

# Calls

- [format](../../../../functions/src/core/task_generator/Task/format.md)

# Called by

- [run](../../../../functions/src/cli/tasks/run.md)
- [formatted_output_has_phases_and_checkpoints](../../../../functions/src/core/task_generator/formatted_output_has_phases_and_checkpoints.md)
