---
type: Rust Function
title: load_graph
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L235-L241
x-okf-rs-fingerprint: sha256:ba44dc27e7fc83f7ad1a87a160ada2d5c879fc5f8d377b393d4c8e0bcdc702b4
x-okf-rs-body-hash: sha256:c297325311d2429dfb5606c3e43d1cb1ed5eaa046ca61d54c27a8475fa4bf180
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/schema/resolve_schema
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/WorkflowSchema/into_graph
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/tasks/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/load_graph_one_step
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn load_graph(name: &str, project_root: &Path) -> Result<(ArtifactGraph, SchemaSource)>`

# Calls

- [resolve_schema](../../../../functions/src/core/schema/resolve_schema.md)
- [into_graph](../../../../functions/src/core/schema/WorkflowSchema/into_graph.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../functions/src/cli/status/run.md)
- [run](../../../../functions/src/cli/tasks/run.md)
- [load_graph_one_step](../../../../functions/src/core/schema/load_graph_one_step.md)
