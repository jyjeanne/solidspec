---
type: Rust Function
title: is_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L15-L20
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:23aee89262b7f4a4d6ef135584d55d690b9cc60c6129f24ff60756ea1af949d2
x-okf-rs-body-hash: sha256:29821dd661fa4b4dd755f54f3c8b6ff573eeeef43bb2e9aeff6c2bf8dbbed584
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/task_generator/is_pending_task
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/is_completed_task
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn is_task(line: &str, prefixes: &[&str]) -> bool`

# Called by

- [is_pending_task](../../../../functions/src/core/task_generator/is_pending_task.md)
- [is_completed_task](../../../../functions/src/core/task_generator/is_completed_task.md)
