---
type: Rust Function
title: read_tasks
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L749-L751
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1ca7e9fcf6fde9073f99c2e9ab710918eef75f6c1ad364b7c143435521f1f256
x-okf-rs-body-hash: sha256:6695562849c5527013401600f231d8d7ab551faf4a84ab44e9cfb1ff52d21272
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/sync_marks_checkmark_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_leaves_unlisted_tasks_unchanged
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_is_idempotent
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_marks_uppercase_checkbox_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_marks_checkbox_pattern
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/sync_empty_log_returns_zero_counts
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn read_tasks(dir: &Path) -> String`

# Called by

- [sync_marks_checkmark_pattern](../../../../functions/src/core/apex/sync_marks_checkmark_pattern.md)
- [sync_leaves_unlisted_tasks_unchanged](../../../../functions/src/core/apex/sync_leaves_unlisted_tasks_unchanged.md)
- [sync_is_idempotent](../../../../functions/src/core/apex/sync_is_idempotent.md)
- [sync_marks_uppercase_checkbox_pattern](../../../../functions/src/core/apex/sync_marks_uppercase_checkbox_pattern.md)
- [sync_marks_checkbox_pattern](../../../../functions/src/core/apex/sync_marks_checkbox_pattern.md)
- [sync_empty_log_returns_zero_counts](../../../../functions/src/core/apex/sync_empty_log_returns_zero_counts.md)
