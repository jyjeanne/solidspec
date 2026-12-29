---
type: Rust Function
title: skip_reason
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/cli/pipeline.rs#L673-L690
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:f2f297780525438f0a6ecad46ed0b59b2c7154c325a0ef3b322a92b2a825deb6
x-okf-rs-body-hash: sha256:e23dd589f1cdd1d055dfafca598b0cb96814080922a33a74b0fa2951cc4f0337
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn skip_reason(phase: &str, _feature_dir: &std::path::Path) -> String`

# Called by

- [run](../../../../functions/src/cli/pipeline/run.md)
