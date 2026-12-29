---
type: Rust Function
title: sync_tasks_from_apex_log
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L316-L362
x-okf-rs-fingerprint: sha256:4471c52e8fac9368815a3f8cc3abd86ef0115b2a8fd14d0de3414256ec36f880
x-okf-rs-body-hash: sha256:c397c5690b7a8e95e12700d2857d5f6c24b75fa11c3159110baed7613e505038
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/apex/extract_completed_task_ids
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/is_pending_task
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/task_id_from_pending
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_marks_uppercase_checkbox_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_marks_checkmark_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_marks_checkbox_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_leaves_unlisted_tasks_unchanged
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_is_idempotent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_preserves_trailing_newline
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_empty_log_returns_zero_counts
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn sync_tasks_from_apex_log(apex_log: &Path, tasks_md: &Path) -> Result<SyncReport>`

# Calls

- [extract_completed_task_ids](../../../../functions/src/core/apex/extract_completed_task_ids.md)
- [is_pending_task](../../../../functions/src/core/task_generator/is_pending_task.md)
- [task_id_from_pending](../../../../functions/src/core/apex/task_id_from_pending.md)

# Called by

- [run](../../../../functions/src/cli/apex/run.md)
- [sync_marks_uppercase_checkbox_pattern](../../../../functions/src/core/apex/sync_marks_uppercase_checkbox_pattern.md)
- [sync_marks_checkmark_pattern](../../../../functions/src/core/apex/sync_marks_checkmark_pattern.md)
- [sync_marks_checkbox_pattern](../../../../functions/src/core/apex/sync_marks_checkbox_pattern.md)
- [sync_leaves_unlisted_tasks_unchanged](../../../../functions/src/core/apex/sync_leaves_unlisted_tasks_unchanged.md)
- [sync_is_idempotent](../../../../functions/src/core/apex/sync_is_idempotent.md)
- [sync_preserves_trailing_newline](../../../../functions/src/core/apex/sync_preserves_trailing_newline.md)
- [sync_empty_log_returns_zero_counts](../../../../functions/src/core/apex/sync_empty_log_returns_zero_counts.md)
