---
type: Rust Function
title: write_plan
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/apex.rs#L560-L566
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:223b8c0ccc8b61cdc168f6ca83f386121777afb51f0a6440ec65bb1fbfa3f436
x-okf-rs-body-hash: sha256:5b16eb4688f0bd82a28decae8ae7a96eae98ee3129fcb9ce010acb90f79e2b00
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
  - target: functions/src/core/apex/context_counts_uppercase_checked_tasks_as_done
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/apex/context_under_16kb_for_typical_feature
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn write_plan(dir: &Path, lines: usize)`

# Called by

- [context_includes_fr_lines](../../../../functions/src/core/apex/context_includes_fr_lines.md)
- [context_includes_user_scenarios](../../../../functions/src/core/apex/context_includes_user_scenarios.md)
- [context_includes_pending_tasks_only](../../../../functions/src/core/apex/context_includes_pending_tasks_only.md)
- [context_task_counts_are_correct](../../../../functions/src/core/apex/context_task_counts_are_correct.md)
- [context_plan_truncated_at_60_lines](../../../../functions/src/core/apex/context_plan_truncated_at_60_lines.md)
- [context_plan_not_truncated_when_under_limit](../../../../functions/src/core/apex/context_plan_not_truncated_when_under_limit.md)
- [context_missing_spec_produces_placeholder](../../../../functions/src/core/apex/context_missing_spec_produces_placeholder.md)
- [context_counts_uppercase_checked_tasks_as_done](../../../../functions/src/core/apex/context_counts_uppercase_checked_tasks_as_done.md)
- [context_under_16kb_for_typical_feature](../../../../functions/src/core/apex/context_under_16kb_for_typical_feature.md)
