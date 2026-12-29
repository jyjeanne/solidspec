---
type: Rust Function
title: is_pending_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L6-L8
x-okf-rs-fingerprint: sha256:122ec0b25bdf46f38ff35becf438f318dd83a6b9f6808731cd77647e761c9b9e
x-okf-rs-body-hash: sha256:84d419a1632c5e3c1ebe0b4f40114148cb93c0d862b9545b92ef86ea264fee08
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/is_task
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/implement/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_pending_task(line: &str) -> bool`

# Calls

- [is_task](../../../../functions/src/core/task_generator/is_task.md)

# Called by

- [run](../../../../functions/src/cli/implement/run.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
