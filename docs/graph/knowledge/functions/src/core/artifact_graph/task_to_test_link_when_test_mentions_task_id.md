---
type: Rust Function
title: task_to_test_link_when_test_mentions_task_id
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L1122-L1137
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:672066f2b1452a2540ef75b8a380ad55bf646d2e7544fe79f136bc71af15d92c
x-okf-rs-body-hash: sha256:13f35b094e18eb0eb50ecf9d382d1708144921c313d5b561ea8787881bb1ff17
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tests_for_task
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn task_to_test_link_when_test_mentions_task_id()`

# Calls

- [build_trace_graph](../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [tests_for_task](../../../../functions/src/core/artifact_graph/TraceGraph/tests_for_task.md)
