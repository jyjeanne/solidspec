---
type: Rust Function
title: is_custom_artifact
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L295-L300
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:d2320c047a95d69f41cdda3645759fd3dd7eef99ed0237d4e84b7efbaf4bec03
x-okf-rs-body-hash: sha256:2f64bf8a7fe8804a5e050b8d0a0e6545d940cbddf5df47d3ffe26389adb35b7c
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/pipeline/schema_artifact_id
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/pipeline/next_step_hint
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/custom_artifacts
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn is_custom_artifact(artifact_id: &str) -> bool`

# Calls

- [schema_artifact_id](../../../../functions/src/core/pipeline/schema_artifact_id.md)

# Called by

- [next_step_hint](../../../../functions/src/core/pipeline/next_step_hint.md)
- [custom_artifacts](../../../../functions/src/core/pipeline/custom_artifacts.md)
