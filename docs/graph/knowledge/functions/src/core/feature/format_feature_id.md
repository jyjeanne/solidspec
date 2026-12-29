---
type: Rust Function
title: format_feature_id
generated:
  by: okf-rs/0.9.0
  at: "2026-05-11T03:46:06Z"
x-okf-rs-source: src/core/feature.rs#L53-L55
x-okf-rs-fingerprint: sha256:f962c9311c57ba9548f4e0df4d3a93eed861b1d5876481210fc487c5b789b626
x-okf-rs-body-hash: sha256:e65252599f3a0bf57d4286a1e3f292bcbe223781b8c66842422236570282fbfc
x-okf-rs-relationships:
  called_by:
  - target: functions/src/cli/intent/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/pipeline/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/cli/specify/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/feature/format_feature_id_zero_pads
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_feature_id(num: u32) -> String`

# Called by

- [run](../../../../functions/src/cli/intent/run.md)
- [run](../../../../functions/src/cli/pipeline/run.md)
- [run](../../../../functions/src/cli/specify/run.md)
- [format_feature_id_zero_pads](../../../../functions/src/core/feature/format_feature_id_zero_pads.md)
