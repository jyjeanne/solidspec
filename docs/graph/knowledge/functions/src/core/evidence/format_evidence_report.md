---
type: Rust Function
title: format_evidence_report
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:43:57Z"
x-okf-rs-source: src/core/evidence.rs#L163-L196
x-okf-rs-fingerprint: sha256:a5fb45b5cf52cd1f67d48229fe3b7afd8322fa57ae8c4c8b5db66cde4270c2eb
x-okf-rs-body-hash: sha256:dca648049937a2dd3ad0c251167409ece3669b76b0b8b3bc025e9a9798079d32
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/cli/evidence/run
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/evidence/format_report_contains_table_and_header
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn format_evidence_report(report: &EvidenceReport) -> String`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [run](../../../../functions/src/cli/evidence/run.md)
- [format_report_contains_table_and_header](../../../../functions/src/core/evidence/format_report_contains_table_and_header.md)
