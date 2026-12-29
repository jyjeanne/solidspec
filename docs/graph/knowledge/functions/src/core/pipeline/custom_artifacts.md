---
type: Rust Function
title: custom_artifacts
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L303-L312
x-okf-rs-fingerprint: sha256:dca179fbcc6913f44115edb6e3f87922230a39dfc7545f267625e70697abb473
x-okf-rs-body-hash: sha256:17866f8fecf9401a8d7c8c8bc7be34d9a68861165f31cb300c77c1122c9e541a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/is_custom_artifact
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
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

`pub fn custom_artifacts(graph: &ArtifactGraph) -> Vec<&str>`

# Calls

- [is_custom_artifact](../../../../functions/src/core/pipeline/is_custom_artifact.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [every_builtin_schema_runs_its_phases_in_narrative_order](../../../../functions/src/core/pipeline/every_builtin_schema_runs_its_phases_in_narrative_order.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
