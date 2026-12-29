---
type: Rust Function
title: sync_empty_log_returns_zero_counts
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L863-L878
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:165a68cce341f0fd25ae03512a8c2f3a00827513a9824ece8b7dd768669f77f3
x-okf-rs-body-hash: sha256:2011ec736f40d062b87e334d42799ad18674ff8e9ccbb34fc12d3c03624bbe0f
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

`fn sync_empty_log_returns_zero_counts()`

# Calls

- [make_tasks_md](../../../../functions/src/core/apex/make_tasks_md.md)
- [make_execute_log](../../../../functions/src/core/apex/make_execute_log.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
- [read_tasks](../../../../functions/src/core/apex/read_tasks.md)
