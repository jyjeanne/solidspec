---
type: Rust Function
title: phase_type
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L165-L170
x-okf-rs-fingerprint: sha256:fef7217ce68478f50d02d83a90941763d9e24c515cfe2a83822ca894a97d4931
x-okf-rs-body-hash: sha256:987129a574cbac20b25c7930d83be8326004c3c2799f399f042a1afb294a3636
x-okf-rs-relationships:
  called_by:
  - target: functions/src/agents/spcx/generate_bodies
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/artifact_graph/ArtifactGraph/first_ready
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/next_step_hint
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/phase_types_correct
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn phase_type(phase: &str) -> PhaseType`

# Called by

- [generate_bodies](../../../../functions/src/agents/spcx/generate_bodies.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [first_ready](../../../../functions/src/core/artifact_graph/ArtifactGraph/first_ready.md)
- [next_step_hint](../../../../functions/src/core/pipeline/next_step_hint.md)
- [phase_types_correct](../../../../functions/src/core/pipeline/phase_types_correct.md)
