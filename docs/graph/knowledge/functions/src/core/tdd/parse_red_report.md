---
type: Rust Function
title: parse_red_report
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T20:17:30Z"
x-okf-rs-source: src/core/tdd.rs#L273-L293
x-okf-rs-fingerprint: sha256:0532920c6e2cef209f3992df1f1777ce58fb5edd74c0459542ae796c02c3ab69
x-okf-rs-body-hash: sha256:23e11fb8a0cdda749c484329315434975791f37ca38b00c4493495a98f7f627a
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/tdd/parse_count_line
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/tdd/parse_red_report_extracts_counts
    resolved_by: tree-sitter
    confidence: exact
  - target: functions/src/core/tdd/parse_red_report_preserves_colon_in_framework_name
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`pub fn parse_red_report(report_path: &Path) -> Result<RedReport>`

# Calls

- [parse_count_line](../../../../functions/src/core/tdd/parse_count_line.md)

# Called by

- [parse_red_report_extracts_counts](../../../../functions/src/core/tdd/parse_red_report_extracts_counts.md)
- [parse_red_report_preserves_colon_in_framework_name](../../../../functions/src/core/tdd/parse_red_report_preserves_colon_in_framework_name.md)
