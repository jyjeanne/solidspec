---
type: Rust Function
title: tasks_have_strict_format
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L263-L274
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f2dd34731c4b13afc63ee30443eb6af48c14f693984194b2a1ec6812d29f72f8
x-okf-rs-body-hash: sha256:057231628f63e054c4bea7b4b8fdb2677f488e0eac366f5bcdfb434293d04813
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/task_generator/generate_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/Task/format
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn tasks_have_strict_format()`

# Calls

- [generate_tasks](../../../../functions/src/core/task_generator/generate_tasks.md)
- [format](../../../../functions/src/core/task_generator/Task/format.md)
