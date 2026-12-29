---
type: Rust Function
title: intent_apex_converts_to_valid_graph
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L522-L527
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:7f93d4727dadbcb73c386bc06c3ca7e567f85dff3150f4bfdfe620f70f2bf37d
x-okf-rs-body-hash: sha256:ef8e65647e3291067ecfd5ae9e8f36889af969ad70dd2a6ace20fb7683e9c29f
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/topological_order
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn intent_apex_converts_to_valid_graph()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [topological_order](../../../../functions/src/core/artifact_graph/ArtifactGraph/topological_order.md)
