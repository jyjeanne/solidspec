---
type: Rust Function
title: sync_leaves_unlisted_tasks_unchanged
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/apex.rs#L817-L829
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:6ea09824339b9aef4e5df8422973aedee7d78ea4ffbc466c2f275344b5202c12
x-okf-rs-body-hash: sha256:2786b0abfe64c41937b797173769c6e6e95184accbb2e74b675aee87e21fc911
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

`fn sync_leaves_unlisted_tasks_unchanged()`

# Calls

- [make_tasks_md](../../../../functions/src/core/apex/make_tasks_md.md)
- [make_execute_log](../../../../functions/src/core/apex/make_execute_log.md)
- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
- [read_tasks](../../../../functions/src/core/apex/read_tasks.md)
