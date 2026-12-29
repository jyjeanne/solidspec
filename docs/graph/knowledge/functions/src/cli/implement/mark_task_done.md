---
type: Rust Function
title: mark_task_done
generated:
  by: okf-rs/0.9.0
  at: "2026-07-26T15:57:19Z"
x-okf-rs-source: src/cli/implement.rs#L77-L82
x-okf-rs-fingerprint: sha256:5b4513e1b44a2f5dbb62bea9f2eef3dc294758bc398b34f888c9f2d432678e0e
x-okf-rs-body-hash: sha256:fb4bc7039c6ce134734c44fb3b261f37c95fc775e0385954dce68cd07c9c6ede
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/implement/mark_task_done_updates_checkbox
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/implement/mark_nonexistent_task_is_noop
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn mark_task_done(tasks_path: &Path, task_id: &str) -> Result<()>`

# Called by

- [mark_task_done_updates_checkbox](../../../../functions/src/cli/implement/mark_task_done_updates_checkbox.md)
- [mark_nonexistent_task_is_noop](../../../../functions/src/cli/implement/mark_nonexistent_task_is_noop.md)
