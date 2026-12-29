---
type: Rust Method
title: format_tree
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L348-L420
x-okf-rs-fingerprint: sha256:afa32921598dfc4925fa7dec264e0dd4168f02c3075266c74a3b057ee2ea0d41
x-okf-rs-body-hash: sha256:eb92d68fc301dab71d4a6687fd38592a9bbdf46e569d14e604ef28d8723a1ac1
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tasks_for_req
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tests_for_task
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/analyzer/format_report
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/format_tree_contains_fr_ids
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_tree(&self) -> String`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)
- [tasks_for_req](../../../../../functions/src/core/artifact_graph/TraceGraph/tasks_for_req.md)
- [tests_for_task](../../../../../functions/src/core/artifact_graph/TraceGraph/tests_for_task.md)

# Called by

- [format_report](../../../../../functions/src/core/analyzer/format_report.md)
- [format_tree_contains_fr_ids](../../../../../functions/src/core/artifact_graph/format_tree_contains_fr_ids.md)
