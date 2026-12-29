---
type: Rust Function
title: extract_completed_task_ids
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L365-L376
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:297cfbc45e0df04d59d6532b7b7520df9721f817c696202906c4dec4d9310b45
x-okf-rs-body-hash: sha256:44a31627e9edf504c10569f8b4fccf99725080082433221d3930d7e71412d471
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/find_task_id_after_completion_marker
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/apex/sync_tasks_from_apex_log
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn extract_completed_task_ids(log: &str) -> Vec<String>`

# Calls

- [find_task_id_after_completion_marker](../../../../functions/src/core/apex/find_task_id_after_completion_marker.md)

# Called by

- [sync_tasks_from_apex_log](../../../../functions/src/core/apex/sync_tasks_from_apex_log.md)
