---
type: Rust Function
title: formatted_output_has_phases_and_checkpoints
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L364-L372
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:14690050bdbec16981c04c79f16d89e321109961fd2a61028d64e97e5d174d9c
x-okf-rs-body-hash: sha256:cfb0eb902996ea80272f0b7b84f671835014066d19693dea8c7f405caa345d6b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/generate_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/format_task_list
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn formatted_output_has_phases_and_checkpoints()`

# Calls

- [generate_tasks](../../../../functions/src/core/task_generator/generate_tasks.md)
- [format_task_list](../../../../functions/src/core/task_generator/format_task_list.md)
