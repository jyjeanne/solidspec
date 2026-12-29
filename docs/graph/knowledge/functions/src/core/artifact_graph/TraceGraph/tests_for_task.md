---
type: Rust Method
title: tests_for_task
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L339-L345
x-okf-rs-fingerprint: sha256:6e794f3dbf84f057b2058dea4c6bf6d5f34c69b9cb19a935cb0cc1a5d8843a19
x-okf-rs-body-hash: sha256:a570d09e40bce8013d7c214bb6012d13a7eee7b7ca6cfca34df31050b7fa53f5
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/artifact_graph/TraceGraph/format_tree
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/task_to_test_link_when_test_mentions_task_id
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn tests_for_task(&self, task_id: &str) -> Vec<&str>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [format_tree](../../../../../functions/src/core/artifact_graph/TraceGraph/format_tree.md)
- [task_to_test_link_when_test_mentions_task_id](../../../../../functions/src/core/artifact_graph/task_to_test_link_when_test_mentions_task_id.md)
