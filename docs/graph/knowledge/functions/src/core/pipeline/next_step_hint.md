---
type: Rust Function
title: next_step_hint
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L179-L195
x-okf-rs-fingerprint: sha256:df345993a17b928bbbe07193d0b2e89053745a3b65159fb2518e920607ea88d9
x-okf-rs-body-hash: sha256:dcfaee6a4a6eeacdbf4d5d607d7d46fb3d0b994a27ca1ddf1ee2e7c925dd0c78
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/phase_type
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/is_custom_artifact
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/status/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/points_at_ship_directly_instead_of_continue
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/points_at_continue_for_a_regular_phase
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/falls_back_to_ship_when_nothing_is_ready
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn next_step_hint(next: Option<&super::artifact_graph::ArtifactNode>) -> String`

# Calls

- [phase_type](../../../../functions/src/core/pipeline/phase_type.md)
- [is_custom_artifact](../../../../functions/src/core/pipeline/is_custom_artifact.md)

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../functions/src/cli/status/run.md)
- [points_at_ship_directly_instead_of_continue](../../../../functions/src/core/pipeline/points_at_ship_directly_instead_of_continue.md)
- [points_at_continue_for_a_regular_phase](../../../../functions/src/core/pipeline/points_at_continue_for_a_regular_phase.md)
- [falls_back_to_ship_when_nothing_is_ready](../../../../functions/src/core/pipeline/falls_back_to_ship_when_nothing_is_ready.md)
- [a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires](../../../../functions/src/core/pipeline/a_custom_schema_runs_the_phases_it_declares_in_the_order_it_requires.md)
