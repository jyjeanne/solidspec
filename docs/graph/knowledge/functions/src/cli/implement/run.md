---
type: Rust Function
title: run
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/cli/implement.rs#L9-L68
x-okf-rs-fingerprint: sha256:bbee46c0627a43aabbc849635b18c1f596c8bc64b218b7c1c02e1625f69c1564
x-okf-rs-body-hash: sha256:4a681161b33767e575e11bb66570034983dbd90eec37204ece288f5815486db7
x-okf-rs-relationships:
  calls:
  - target: functions/src/config/find_project_root
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/resolve_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/manager/load_registry
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/extensions/hooks/fire_hooks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/count_tasks
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/is_pending_task
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn run(feature_id: Option<&str>, pass: Option<u32>) -> Result<()>`

# Calls

- [find_project_root](../../../../functions/src/config/find_project_root.md)
- [resolve_feature](../../../../functions/src/core/feature/resolve_feature.md)
- [load_registry](../../../../functions/src/extensions/manager/load_registry.md)
- [fire_hooks](../../../../functions/src/extensions/hooks/fire_hooks.md)
- [count_tasks](../../../../functions/src/core/task_generator/count_tasks.md)
- [is_pending_task](../../../../functions/src/core/task_generator/is_pending_task.md)
