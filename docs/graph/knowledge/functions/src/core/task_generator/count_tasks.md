---
type: Rust Function
title: count_tasks
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/task_generator.rs#L23-L26
x-okf-rs-fingerprint: sha256:b95d49e63a5a75bcbecd08fbcab70f5449fb9c0f2f27382fbac06cd50acaf985
x-okf-rs-body-hash: sha256:6f85625ebb0846a3f9004cc83fc44724d10b893fd54a206332702f3934bd85f1
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/apex/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/implement/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/analyzer/analyze_feature
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/all_tasks_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/task_generator/count_tasks_ignores_the_format_described_in_text
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/extract_task_summary
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/count_pending_tasks
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn count_tasks(content: &str) -> (usize, usize)`

# Called by

- [run](../../../../functions/src/cli/apex/run.md)
- [run](../../../../functions/src/cli/implement/run.md)
- [analyze_feature](../../../../functions/src/core/analyzer/analyze_feature.md)
- [all_tasks_checked](../../../../functions/src/core/artifact_graph/all_tasks_checked.md)
- [count_tasks_ignores_the_format_described_in_text](../../../../functions/src/core/task_generator/count_tasks_ignores_the_format_described_in_text.md)
- [extract_task_summary](../../../../functions/src/core/tdd/extract_task_summary.md)
- [count_pending_tasks](../../../../functions/src/core/tdd/count_pending_tasks.md)
