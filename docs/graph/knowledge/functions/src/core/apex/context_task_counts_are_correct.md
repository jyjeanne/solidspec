---
type: Rust Function
title: context_task_counts_are_correct
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L637-L645
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:da01b35593610f4ba7f8652e515c06cf5c9634c03af32f0a37677176648e0e8b
x-okf-rs-body-hash: sha256:9a085fdc79fc5b8a8e17bb3cc092ccf4d8b7747391afce758bbb3a7070752230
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

`fn context_task_counts_are_correct()`

# Calls

- [write_plan](../../../../functions/src/core/apex/write_plan.md)
- [write_tasks](../../../../functions/src/core/apex/write_tasks.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
