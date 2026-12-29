---
type: Rust Function
title: req_to_task_links_created
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:21:45Z"
x-okf-rs-source: src/core/artifact_graph.rs#L1093-L1103
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:8a41e815d55005b9e672a4298f69345eea4d1c74928496dab22cc97f316a82a1
x-okf-rs-body-hash: sha256:890c9e51d4dcc7765eb117e792cbd255cb813fc553b6348baebfecd313a6efc6
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/build_trace_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/TraceGraph/tasks_for_req
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn req_to_task_links_created()`

# Calls

- [build_trace_graph](../../../../functions/src/core/artifact_graph/build_trace_graph.md)
- [tasks_for_req](../../../../functions/src/core/artifact_graph/TraceGraph/tasks_for_req.md)
