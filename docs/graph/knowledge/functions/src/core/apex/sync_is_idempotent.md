---
type: Rust Function
title: sync_is_idempotent
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L811-L822
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:db3f941e8d95dfe044b3ec510d2ded6631eb62bbdddf2d8ee146e26bdfc8c0f2
x-okf-rs-body-hash: sha256:5447ab05c3129582991343886a41ca48577b9f4cd9e42de46ebb86be02ae2075
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/make_tasks_md
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/make_execute_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/read_tasks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn sync_is_idempotent()`

# Calls

- [make_tasks_md](../../../../functions/src/core/apex/make_tasks_md.md)
- [make_execute_log](../../../../functions/src/core/apex/make_execute_log.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
- [read_tasks](../../../../functions/src/core/apex/read_tasks.md)
