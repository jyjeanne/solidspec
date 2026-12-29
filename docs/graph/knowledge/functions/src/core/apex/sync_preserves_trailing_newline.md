---
type: Rust Function
title: sync_preserves_trailing_newline
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L846-L860
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:7e6c1768cd666fc64a0dc81ca97988829196e8541d222b9796c94d3031e5a009
x-okf-rs-body-hash: sha256:c27ed335a25a17079d77b6989bae4dbbb38e8936c0f5c4fc66bf2709ef2c46cb
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/make_execute_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn sync_preserves_trailing_newline()`

# Calls

- [make_execute_log](../../../../functions/src/core/apex/make_execute_log.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
