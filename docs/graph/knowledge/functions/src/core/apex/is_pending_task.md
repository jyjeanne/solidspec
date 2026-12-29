---
type: Rust Function
title: is_pending_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L297-L305
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:0d30b26e67cf3a5bfa52046d047cc582d15c38f091eb4135db46a93fefeadf9a
x-okf-rs-body-hash: sha256:7482b258938a9be5d63d1e1f414233a023003a21794c8a4e2e8d1e58ddc07dd1
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/build_solidspec_context
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn is_pending_task(line: &str) -> bool`

# Called by

- [build_solidspec_context](../../../../functions/src/core/apex/build_solidspec_context.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
