---
type: Rust Function
title: parse_severity
generated:
  by: okf-rs/0.9.0
  at: "2026-12-29T19:19:11Z"
x-okf-rs-source: src/core/fan_out.rs#L458-L472
x-okf-rs-visibility: private
x-okf-rs-fingerprint: sha256:1af0a95b8d62f2d567bae541d9b5b7de123e51a11cc332e2ca36f7af7ecf3da3
x-okf-rs-body-hash: sha256:8778dbe84935e041e649b545ea1460df502c44082d65341b003920582542f6f0
x-okf-rs-relationships:
  calls:
  - target: functions/src/core/intent_parser/IntentStatus/as_str
    resolved_by: tree-sitter
    confidence: exact
  called_by:
  - target: functions/src/core/fan_out/parse_findings_from_output
    resolved_by: tree-sitter
    confidence: exact
---

# Signature

`fn parse_severity(s: &str) -> Option<Severity>`

# Calls

- [as_str](../../../../functions/src/core/intent_parser/IntentStatus/as_str.md)

# Called by

- [parse_findings_from_output](../../../../functions/src/core/fan_out/parse_findings_from_output.md)
