---
type: Rust Method
title: into_graph
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:57:35Z"
x-okf-rs-source: src/core/schema.rs#L91-L105
x-okf-rs-fingerprint: sha256:9914fa8491a934f88a772533214944aabd1ffaa99d1ef085a26e3046dcb1e38d
x-okf-rs-body-hash: sha256:529ccdfb66477e9709bc491fdbae60bad8cd947d560ca0e4e3489caaff9c5e2b
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/artifact_graph/ArtifactGraph/new
    resolved_by: tree-sitter-receiver
    confidence: semantic
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/graph_for
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/load_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/schema_converts_to_valid_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/apex_driven_converts_to_valid_graph
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/schema/intent_apex_converts_to_valid_graph
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn into_graph(self) -> Result<ArtifactGraph, String>`

# Calls

- [new](../../../../../functions/src/core/artifact_graph/ArtifactGraph/new.md)

# Called by

- [generate_bodies](../../../../../functions/src/agents/spcx/generate_bodies.md)
- [implement_is_complete_only_once_every_task_is_checked](../../../../../functions/src/core/artifact_graph/implement_is_complete_only_once_every_task_is_checked.md)
- [ship_waits_for_every_code_writing_phase](../../../../../functions/src/core/artifact_graph/ship_waits_for_every_code_writing_phase.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
- [graph_for](../../../../../functions/src/core/pipeline/graph_for.md)
- [load_graph](../../../../../functions/src/core/schema/load_graph.md)
- [schema_converts_to_valid_graph](../../../../../functions/src/core/schema/schema_converts_to_valid_graph.md)
- [apex_driven_converts_to_valid_graph](../../../../../functions/src/core/schema/apex_driven_converts_to_valid_graph.md)
- [intent_apex_converts_to_valid_graph](../../../../../functions/src/core/schema/intent_apex_converts_to_valid_graph.md)
