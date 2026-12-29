---
type: Rust Method
title: tasks_for_req
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L331-L337
x-okf-rs-fingerprint: sha256:7abe85b07c7576bdb727c42f4c818b7cb6d8caa72bbfbcb1bf622da1de88a70d
x-okf-rs-body-hash: sha256:3a2718d987a341d73ecef43ebdecef0d7f1d26a1a3944e4724d916addfe6acb1
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/artifact_graph/TraceGraph/format_tree
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/req_to_task_links_created
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn tasks_for_req(&self, req_id: &str) -> Vec<&str>`

# Calls

- [as_str](../../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [format_tree](../../../../../functions/src/core/artifact_graph/TraceGraph/format_tree.md)
- [req_to_task_links_created](../../../../../functions/src/core/artifact_graph/req_to_task_links_created.md)
