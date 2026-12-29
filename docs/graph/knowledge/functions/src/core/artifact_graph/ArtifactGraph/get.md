---
type: Rust Method
title: get
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/artifact_graph.rs#L90-L92
x-okf-rs-fingerprint: sha256:9f30742234a6023decf41c1214e6eb9ab59e84dc06c5fcdafa987e85722eae8a
x-okf-rs-body-hash: sha256:f3c1b2f3fd64278fac4a1b98eca6b4fcdbd41ff3aa36847ee996bedb407bfba6
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/artifact_graph/tasks_requires_spec_and_plan
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/should_skip
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/agent_failure_unresolved
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/phases_for_graph
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/requires
    resolved_by: tree-sitter-receiver
    confidence: semantic
  - target: functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
    resolved_by: tree-sitter-receiver
    confidence: semantic
---

# Signature

`pub fn get(&self, id: &str) -> Option<&ArtifactNode>`

# Called by

- [tasks_requires_spec_and_plan](../../../../../functions/src/core/artifact_graph/tasks_requires_spec_and_plan.md)
- [first_ready_advances_as_artifacts_complete](../../../../../functions/src/core/artifact_graph/first_ready_advances_as_artifacts_complete.md)
- [should_skip](../../../../../functions/src/core/pipeline/should_skip.md)
- [agent_failure_unresolved](../../../../../functions/src/core/pipeline/agent_failure_unresolved.md)
- [phases_for_graph](../../../../../functions/src/core/pipeline/phases_for_graph.md)
- [requires](../../../../../functions/src/core/pipeline/requires.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
