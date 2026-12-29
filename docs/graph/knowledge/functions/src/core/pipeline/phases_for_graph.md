---
type: Rust Function
title: phases_for_graph
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L262-L283
x-okf-rs-fingerprint: sha256:9a1baf73ef0083412ca0d1c1b99f6648b7105f2d58b5ff36df74321e96f4c30e
x-okf-rs-body-hash: sha256:58030bf8b126a57ac6d22cb14c10108948c57f6b82b8388875794797dca7101b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/get
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/schema_artifact_id
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/requires
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/filter_phases
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/every_builtin_schema_runs_its_phases_in_narrative_order
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn phases_for_graph(graph: &ArtifactGraph) -> Vec<&'static str>`

# Calls

- [get](../../../../functions/src/core/artifact_graph/ArtifactGraph/get.md)
- [schema_artifact_id](../../../../functions/src/core/pipeline/schema_artifact_id.md)
- [requires](../../../../functions/src/core/pipeline/requires.md)

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [filter_phases](../../../../functions/src/core/pipeline/filter_phases.md)
- [every_builtin_schema_runs_its_phases_in_narrative_order](../../../../functions/src/core/pipeline/every_builtin_schema_runs_its_phases_in_narrative_order.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
