---
type: Rust Function
title: context_includes_pending_tasks_only
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L621-L634
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d0edffe1aa4d874607ab8a476259077f0e4ff2aba4624e86b65f87e24fa74dc8
x-okf-rs-body-hash: sha256:8f46fd23341480cd1f821eebe8ddb5f2037dde524e032e7de482ad408a99d674
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/write_plan
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/write_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn context_includes_pending_tasks_only()`

# Calls

- [write_plan](../../../../functions/src/core/apex/write_plan.md)
- [write_tasks](../../../../functions/src/core/apex/write_tasks.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
