---
type: Rust Function
title: a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
tags:
- test
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L497-L515
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:4a9cff8d2c9d6f7f3f72e8abe56adeead1233fda823d7d958d98ddc424f34755
x-okf-rs-body-hash: sha256:4578aa078d93d5ea145dba00c3f0d084a84fdc40e366ea820ce1e4d5b42779cd
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/WorkflowSchema/parse
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/custom_artifacts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/next_step_hint
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`fn a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires()`

# Calls

- [parse](../../../../functions/src/core/schema/WorkflowSchema/parse.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)
- [phases_for_graph](../../../../functions/src/core/pipeline/phases_for_graph.md)
- [custom_artifacts](../../../../functions/src/core/pipeline/custom_artifacts.md)
- [next_step_hint](../../../../functions/src/core/pipeline/next_step_hint.md)
- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
