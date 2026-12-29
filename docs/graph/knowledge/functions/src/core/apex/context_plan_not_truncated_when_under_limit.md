---
type: Rust Function
title: context_plan_not_truncated_when_under_limit
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L642-L650
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:91fbbb732ae54ef8af61f2104be14fbd39d0135ad9d4070de41b5bcb114b908d
x-okf-rs-body-hash: sha256:24cee63dfe3af852d7959d9fe036b1b7d3a27edebdce930c7a9fd98f1d25ba1d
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

`fn context_plan_not_truncated_when_under_limit()`

# Calls

- [write_plan](../../../../functions/src/core/apex/write_plan.md)
- [write_tasks](../../../../functions/src/core/apex/write_tasks.md)
- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
