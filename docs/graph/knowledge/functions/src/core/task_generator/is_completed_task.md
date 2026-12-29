---
type: Rust Function
title: is_completed_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L11-L13
x-okf-rs-fingerprint: sha256:e8dfc68c0ab5d625c16a620cc10316b5699ef3a6fd3f5219ed8206aaf49cd1d6
x-okf-rs-body-hash: sha256:9d45c9235bb5a3569e18cdf262f2e2611629ab26fb25028fd735f9de2fb80203
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/is_task
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn is_completed_task(line: &str) -> bool`

# Calls

- [is_task](../../../../functions/src/core/task_generator/is_task.md)

# Called by

- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
