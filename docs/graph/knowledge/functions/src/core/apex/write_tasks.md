---
type: Rust Function
title: write_tasks
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L568-L576
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:e615a25b2bdeca7d4b013282405c4276d7a893db3d27d470588a7272622c83b0
x-okf-rs-body-hash: sha256:46ee5826da62593fdfcfc3a2153d7e56496f7521cf8b6ff087740c1d7287dcef
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/apex/context_includes_fr_lines
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_includes_user_scenarios
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_includes_pending_tasks_only
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_task_counts_are_correct
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_plan_truncated_at_60_lines
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_plan_not_truncated_when_under_limit
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_missing_spec_produces_placeholder
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_tasks(dir: &Path)`

# Called by

- [context_includes_fr_lines](../../../../functions/src/core/apex/context_includes_fr_lines.md)
- [context_includes_user_scenarios](../../../../functions/src/core/apex/context_includes_user_scenarios.md)
- [context_includes_pending_tasks_only](../../../../functions/src/core/apex/context_includes_pending_tasks_only.md)
- [context_task_counts_are_correct](../../../../functions/src/core/apex/context_task_counts_are_correct.md)
- [context_plan_truncated_at_60_lines](../../../../functions/src/core/apex/context_plan_truncated_at_60_lines.md)
- [context_plan_not_truncated_when_under_limit](../../../../functions/src/core/apex/context_plan_not_truncated_when_under_limit.md)
- [context_missing_spec_produces_placeholder](../../../../functions/src/core/apex/context_missing_spec_produces_placeholder.md)
