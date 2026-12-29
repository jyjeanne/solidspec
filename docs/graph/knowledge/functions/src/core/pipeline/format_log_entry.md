---
type: Rust Function
title: format_log_entry
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/pipeline.rs#L355-L393
x-okf-rs-fingerprint: sha256:06b654ad983854a9d0828fbe11b7eaf9f4b274781458a4b71646dae298409c13
x-okf-rs-body-hash: sha256:0fe0bec3ec23b7cbdea40f460bd61df65a0e922bab588ec0b177cdca1d7f4c52
x-okf-rs-relationships:
  called_by:
  - target: functions/src/core/pipeline/write_log
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/pipeline/format_log_has_table_and_totals
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_log_entry(results: &[PhaseResult]) -> String`

# Called by

- [write_log](../../../../functions/src/core/pipeline/write_log.md)
- [format_log_has_table_and_totals](../../../../functions/src/core/pipeline/format_log_has_table_and_totals.md)
